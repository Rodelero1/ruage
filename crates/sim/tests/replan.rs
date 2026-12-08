//! **R1: the re-plan must not accumulate the bodies it has already met** (D239 rows 29-30, the owner's ruling: adopt the game).
//!
//! Two claims, both from the game's own behaviour and neither true of this engine before this slice:
//!
//! 1. **A second re-plan is not longer than the first.** The re-plan folded `route.avoiding` - every body the route had already
//!    been planned around - into the search's **obstacle tiles**, so each meeting added a tile the search had to go round: a
//!    walker who met three men in a row ended up with a route that detoured round three patches of ground he had long passed.
//!    The game keeps that set in the classifier (which bodies are non-past) and never hands it to the search as ground.
//! 2. **A body at rest that is not past is a collision, not a step-through.** `collide`'s rule 6 took the step anyway
//!    (`TakeAtRest`), unbounded, after asking for a re-path - so the route round the man arrived one tick *after* we had already
//!    walked through him. The original's epilogue has no such arm.
//!
//! Written before either change (D7, SPEC §11).

use std::path::PathBuf;

use ruage_fixed::Fixed;
use ruage_sim::{Command, EntityId, EntityKind, World};

fn repo(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

fn pack() -> Option<ruage_data::ContentPack> {
    let units = repo("config/gamedata/units.toml");
    if !units.exists() {
        eprintln!(
            "skipping: {} is not present (generated data, D8)",
            units.display()
        );
        return None;
    }
    Some(ruage_data::ContentPack::load(&repo("config")).expect("the pack"))
}

fn a_world(pack: &ruage_data::ContentPack) -> World {
    let mut economy = pack.economy.clone();
    economy.start.civs = vec!["British".to_owned()];
    economy.start.stock = [("food".to_owned(), 2_000), ("wood".to_owned(), 2_000)]
        .into_iter()
        .collect();
    let mut world = World::new(&pack.sim, 7).expect("world");
    world
        .seed_from(&pack.map, &economy, &pack.units)
        .expect("seeding");
    world
        .load_resources(&pack.resources)
        .expect("the pack fits the stockpile");
    world
        .load_research(&pack.techs, &pack.effects)
        .expect("research tables");
    world.load_civs(&pack.civs).expect("the civ table");
    world
}

/// A villager on a tile centre, landed.
fn a_villager(world: &mut World, id: u32, column: i64, row: i64) -> EntityId {
    let villager = world.role_unit("villager").expect("a villager role");
    let scale = world.scale();
    world
        .submit_checked(Command::Spawn {
            id: EntityId(id),
            player: 1,
            kind: EntityKind::Unit,
            unit: Some(villager),
            position: (
                Fixed::from_raw(column * scale + scale / 2),
                Fixed::from_raw(row * scale + scale / 2),
            ),
            speed: Fixed::parse("0.8", scale).expect("a speed"),
            hp: 25,
            amount: 0,
        })
        .expect("a villager");
    world.step().expect("the villager lands");
    EntityId(id)
}

/// **A man who has stopped is walked round, not through** (row 29, D320 as restated 2026-12-08 to the stand-is-solid
/// rule, owner Q5). The old outcome - the walker going through the rester once past - is the Stack this rule removes:
/// the first penetration is refused, the re-plan is made from outside (the held filter only walks *out* of a box),
/// and the walk bends round with a pause drawn, never going strictly inside. What this still catches is the deleted
/// arm's shape and the 600-sink: no re-plan issued, no pause drawn, or the walker never arriving. The past chain itself
/// stays pinned where no room exists by `head_on`'s corridor rester.
/// The meeting is forced the way `step_decision.rs` forces its own: the friend is put on the walker's row **after** the route
/// exists, so he is met rather than planned around (D210b).
/// **Ignored: deleting the arm deadlocks two soldiers in a lane** (measured 2026-11-16, in this same session). With rule 6's
/// unit arm gone the walker stops at the reach and re-plans, which is right - but `group_overlap.rs`'s head-on pair then stand
/// one tile apart for 2,000 ticks ("both have to arrive: a at (5,1), b at (5,2)") and its mate fixture never meets at all.
/// The resolution the game uses is the **past** rule: once one of them is paused he stops moving, the other's re-plan is
/// stamped later, and the stopped man is walked through. That chain does not complete here yet, so the arm stays and this
/// fixture is the specification for the slice that completes it.
#[test]
fn a_stopped_friend_is_only_walked_through_after_the_replan() {
    let Some(pack) = pack() else { return };
    let mut world = a_world(&pack);
    let row = 4i64;
    let walker = a_villager(&mut world, 9_500, 4, row);
    world
        .submit_checked(Command::Move {
            target: None,
            unit: walker,
            to: (30, row as u16),
        })
        .expect("a walk across the map");
    world.step().expect("the order lands");

    // **The friend must have moved *after* the walker's route was planned**, or he is "past" and the game walks through him
    // too (`path->createdAt >= other->lastMoveTime`, and a never-moved body's `lastMoveTime` is its birth). So he is made to
    // walk a tile towards the walker and then stops: `last_moved > route.created`, which is exactly the not-past case row 29
    // is about.
    let scale = world.scale();
    let ahead = world.position(walker).expect("a walker").0.raw() / scale + 8;
    let friend = a_villager(&mut world, 9_600, ahead, row);
    world
        .submit_checked(Command::Move {
            target: None,
            unit: friend,
            to: (u16::try_from(ahead - 1).expect("a column"), row as u16),
        })
        .expect("he walks towards the walker");
    for _ in 0..40 {
        world.step().expect("a tick");
    }
    world
        .submit_checked(Command::Stop { unit: friend })
        .expect("and stops where he is");
    world.step().expect("the stop lands");
    world
        .step()
        .expect("and one more, so he has not moved this tick");

    // **The game's chain, restated: refuse, re-plan, pause, round.** A rester who moved after the route was drawn is
    // *not past*, so he is a collision: the mover refuses the penetration and re-plans from outside, the loser is
    // paused, and the walk bends round - never going strictly inside.
    // **Restated 2026-12-07 to the owner's stop-at-contact rule: the walker holds off and rounds** (and 2026-12-08
    // stand-is-solid: the penetration is refused, never taken). The old shape took one step into the rester at the
    // meeting and judged the round after it; a press-deeper refusal stops a step short instead, so the meeting never
    // happens - the round is the whole encounter. What this pins is the rule itself (never inside, even mid-round),
    // the arrival that proves the round happened instead of a wedge, and the chain's own invariants below.
    let reach = world.reach_between(walker, friend).raw();
    let repaths_before = world.repaths();
    let mut closest = i64::MAX;
    let mut inside_not_past: u64 = 0;
    let mut got_past = false;
    let mut pause_seen = false;
    let friend_stopped_at = {
        let p = world.position(friend).expect("the rester stands");
        (p.0.raw() / world.scale(), p.1.raw() / world.scale())
    };
    for _ in 0..600 {
        world.step().expect("a tick");
        if world
            .entity(walker)
            .is_some_and(|entity| entity.pause_remaining > 0)
            || world
                .entity(friend)
                .is_some_and(|entity| entity.pause_remaining > 0)
        {
            pause_seen = true;
        }
        let (a, b) = (
            world.position(walker).expect("alive"),
            world.position(friend).expect("alive"),
        );
        let (dx, dy) = (a.0.raw() - b.0.raw(), a.1.raw() - b.1.raw());
        let apart = (dx * dx + dy * dy).isqrt();
        closest = closest.min(apart);
        let past = world.is_past(walker, friend);
        if apart < reach && !past {
            inside_not_past += 1;
        }
        if past {
            got_past = true;
        }
    }
    assert!(
        closest >= reach,
        "MEASURED the walker went inside the stopped friend: closest {closest} raw against the {reach} raw reach"
    );
    let here = (
        world.position(walker).expect("alive").0.raw() / world.scale(),
        world.position(walker).expect("alive").1.raw() / world.scale(),
    );
    assert!(
        (here.0 - 30).abs() <= 2 && (here.1 - row).abs() <= 2,
        "the walker never got round the stopped friend: at {here:?} for (30, {row}) after 600 ticks"
    );
    // NOTE: the floor above subsumes `inside_not_past` - that counter is 0 while no tick ends inside,
    // so it survives here as the diagnostic for a regression that breaks the floor, not as a second gate.
    assert!(
        got_past,
        "the rester never became past after the walker's re-plan: the re-plan is not stamping fresh"
    );
    assert!(
        inside_not_past <= 60,
        "the walker spent {inside_not_past} ticks inside a friend who was **not** past: the game's chain answers that in one re-plan and a pause of at most 1.5 s, i.e. 60 ticks"
    );
    let replans = world.repaths() - repaths_before;
    assert!(
        replans <= 4,
        "the walker re-planned {replans} times in 600 ticks against a man who never moved: the re-plan is not taking a fresh \
         stamp, so every tick answers the same collision again"
    );
    assert!(
        pause_seen,
        "no pause was drawn on either man in 600 ticks against a mid-lane rester"
    );
    assert!(
        world.repaths() > repaths_before,
        "no re-plan was issued in 600 ticks against a mid-lane rester"
    );
    let (tx, ty) = (
        world.position(walker).expect("alive").0.raw() / world.scale(),
        world.position(walker).expect("alive").1.raw() / world.scale(),
    );
    assert!(
        (tx - 30).abs() <= 1,
        "and the walker still walks round and arrives: tile {tx} {ty}"
    );
    assert_eq!(
        {
            let p = world.position(friend).expect("the rester stands");
            (p.0.raw() / world.scale(), p.1.raw() / world.scale())
        },
        friend_stopped_at,
        "the rester stands where he stopped"
    );
}
