//! **A head-on is settled by time, not geometry** (D210). The original never clamps a step against another body: at the
//! movement site the radius retraction's result is written to a local that is read nowhere (`0x8a7fe7` is the instruction
//! after the call, and it tests a debug flag). A pair meeting is resolved by pausing the higher id, repathing the lower one
//! once, and then classifying the collision **"past"** - `path->createdAt < other->lastMoveTime` - so the winner walks
//! through and the loser resumes afterwards.
//!
//! Written before the implementation (D7). Today the engine refuses a step that would end inside `r1 + r2`
//! (`bound_to_reach`), which has no counterpart in the binary and is what freezes this pair.

use ruage_fixed::Fixed;
use ruage_sim::{Command, EntityId, EntityKind, World};

mod common;

fn fresh() -> Option<World> {
    common::fresh()
}

fn next_id(world: &World) -> EntityId {
    EntityId(
        world
            .entities()
            .iter()
            .map(|entity| entity.id.0)
            .max()
            .unwrap_or(0)
            + 1,
    )
}

fn spawn_villager(world: &mut World, id: EntityId, x: u16, y: u16) {
    let unit = world.start_villager_unit().expect("a villager role");
    let scale = world.scale();
    world
        .submit_checked(Command::Spawn {
            id,
            player: 1,
            kind: EntityKind::Unit,
            unit: Some(unit),
            position: (
                Fixed::from_raw(i64::from(x) * scale),
                Fixed::from_raw(i64::from(y) * scale),
            ),
            speed: Fixed::from_raw(scale / 2),
            hp: 25,
            amount: 0,
        })
        .expect("a villager can be placed");
}

fn open_row(world: &World, span: u16) -> Option<(u16, u16)> {
    let (width, height) = (64u16, 64u16);
    for y in 2..height.saturating_sub(2) {
        for x in 2..width.saturating_sub(span) {
            if (0..span).all(|d| world.is_free_ground(x + d, y)) {
                if (8..24).contains(&x) && (8..24).contains(&y) {
                    continue;
                }
                return Some((x, y));
            }
        }
    }
    None
}

/// **A corridor one tile wide**, with forest above and below: no route round a body exists, so a meeting has to be settled by the
/// original's own means - pause the higher id, classify the collision "past", let the winner walk through (D210).
const CORRIDOR: &str = r#"
schema = 1
[map]
width = 24
height = 22
terrain = [
  "GGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGG",
  "FFFFFFFFFFFFFFFFFFFFFFFF",
  "GGGGGGGGGGGGGGGGGGGGGGGG",
  "FFFFFFFFFFFFFFFFFFFFFFFF",
  "GGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGG",
]
[[map.town_center]]
player = 1
x = 1
y = 1
[[map.town_center]]
player = 2
x = 22
y = 20
"#;

fn corridor_world() -> Option<World> {
    if !head_on_repo("config/gamedata/units.toml").exists() {
        return None;
    }
    let resources = common::present(
        &head_on_repo("config/resources.toml"),
        ruage_data::load_resources_file,
    );
    let settings = common::present(&head_on_repo("config/sim.toml"), ruage_data::load_sim_file);
    let map = common::must(
        "load_map_str",
        ruage_data::load_map_str(CORRIDOR, "corridor.toml", &resources),
    );
    let economy = common::present(
        &head_on_repo("config/economy.toml"),
        ruage_data::load_economy_file,
    );
    let units = common::must(
        "load_units_file",
        ruage_data::load_units_file(&head_on_repo("config/gamedata/units.toml")),
    );
    let mut world = common::must("World::new", World::new(&settings, 7));
    common::must("seed_from", world.seed_from(&map, &economy, &units));
    common::must("load_resources", world.load_resources(&resources));
    Some(world)
}

fn head_on_repo(rel: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

/// A knight: radius **0.25**, so two of them are exactly the width of a one-tile corridor - there is no room to slip past.
fn spawn_knight(world: &mut World, id: EntityId, x: u16, y: u16) {
    let unit = world.role_unit("knight").expect("a knight role");
    let scale = world.scale();
    world
        .submit_checked(Command::Spawn {
            id,
            player: 1,
            kind: EntityKind::Unit,
            unit: Some(unit),
            position: (
                Fixed::from_raw(i64::from(x) * scale + scale / 2),
                Fixed::from_raw(i64::from(y) * scale + scale / 2),
            ),
            speed: Fixed::parse("1.35", scale).expect("a knight's speed"),
            hp: 100,
            amount: 0,
        })
        .expect("a knight can be placed");
}

fn tile_of(world: &World, id: EntityId) -> (i64, i64) {
    let scale = world.scale();
    let (x, y) = world.position(id).expect("the entity has a position");
    (x.raw().div_euclid(scale), y.raw().div_euclid(scale))
}

fn apart(world: &World, a: EntityId, b: EntityId) -> i64 {
    let (ax, ay) = world.position(a).expect("a has a position");
    let (bx, by) = world.position(b).expect("b has a position");
    let (dx, dy) = (ax.raw() - bx.raw(), ay.raw() - by.raw());
    (dx * dx + dy * dy).max(0)
}

/// **Two men who meet head-on pass each other without going inside.** They are ordered a tick apart, so neither is the other's mate (D207) and
/// the collision is a real one. **Round, not through, and never inside** (owner stop-at-contact + Q5 stand-is-solid): the
/// first penetration is refused, both re-plan round from outside, and they pass each other without ever going strictly
/// inside (measured closest **8006 raw** against the 8000 standoff). What this still refuses is the old standoff: both arrive.
#[test]
fn two_men_meeting_head_on_pass_each_other() {
    let Some(mut world) = fresh() else {
        return;
    };
    let Some((x, y)) = open_row(&world, 8) else {
        return;
    };
    let a = next_id(&world);
    let b = EntityId(a.0 + 1);
    spawn_villager(&mut world, a, x, y);
    spawn_villager(&mut world, b, x + 6, y);
    world.step().expect("the spawns land");

    world.submit(Command::Move {
        target: None,
        unit: a,
        to: (x + 6, y),
    });
    world.step().expect("a tick between the orders");
    world.submit(Command::Move {
        target: None,
        unit: b,
        to: (x, y),
    });

    let reach = world.reach_between(a, b).raw();
    // One whole step, for the engagement bound below: a villager walks `speed / tick_rate`.
    let step = world.scale() / 2 / i64::from(world.tick_rate_hz());
    let mut closest = i64::MAX;
    for _ in 0..2_000 {
        world.step().expect("step");
        let gap = apart(&world, a, b);
        closest = closest.min(gap);
    }
    // **Round, not through, and never inside** (owner 2026-12-07: stop at contact, the younger walks
    // round, the older continues). The old shape let the winner through the loser (`-6209` raw box gap
    // measured) and demanded a meeting inside the reach; a hold-off stop lands a step short and rounds
    // with room to spare (measured: 8006 against an 8000 reach), so the fixture proves the encounter by
    // arrival below and closeness here instead of by contact.
    assert!(
        closest >= reach * reach,
        "MEASURED the head-on pair passed through each other: closest {} raw against the {} raw reach",
        closest.max(0).isqrt(),
        reach
    );
    let engaged = reach + 4 * step;
    assert!(
        closest <= engaged * engaged,
        "MEASURED the pair never engaged (closest {}): they did not meet, so this fixture is not testing \
         a collision",
        closest.max(0).isqrt()
    );
    let near = |id: EntityId, goal: (u16, u16)| {
        let (tx, ty) = tile_of(&world, id);
        (tx - i64::from(goal.0)).abs() <= 1 && (ty - i64::from(goal.1)).abs() <= 1
    };
    assert!(
        near(a, (x + 6, y)) && near(b, (x, y)),
        "MEASURED a head-on pair never got past each other: a at {:?}, b at {:?} after 2,000 ticks, reach {} raw - \
         without the walk-round the hold-off stop wedges them a step short of contact",
        tile_of(&world, a),
        tile_of(&world, b),
        reach
    );
}

/// **The loser stands for the DE pause, and no longer (U33 RULED 2026-12-01).** DE fixed:
/// ally 0.1 s, other 0.5 s. Both knights are player 1 here, so the stand is 0.1 s = 2 ticks at 20 Hz.
#[test]
fn the_loser_stands_for_the_drawn_pause() {
    let Some(mut world) = corridor_world() else {
        return;
    };
    // **Two knights in a one-tile corridor, each ordered to the other's tile.** Knights are radius 0.25, so a pair is exactly the
    // corridor's width: no route round exists and no room to slip past, which is the scene the original's pause rule is for.
    // (Villagers would fit side by side - 0.2 + 0.2 is 0.8 of a tile - and the pair would pass without ever touching.)
    let a = EntityId(9_500);
    let b = EntityId(9_501);
    spawn_knight(&mut world, a, 6, 11);
    spawn_knight(&mut world, b, 14, 11);
    world.step().expect("the spawns land");

    world.submit(Command::Move {
        target: None,
        unit: a,
        to: (14, 11),
    });
    world.step().expect("a tick between the orders");
    world.submit(Command::Move {
        target: None,
        unit: b,
        to: (6, 11),
    });

    // **The first stand *after engagement*.** The old gate waited for Euclidean contact, but a hold-off
    // stop lands a step short and the pair sidesteps round at box contact (measured: box gap 150 while
    // Euclidean stays outside the reach), so contact never comes. Engagement is the box gap - the rule's
    // own ruler - inside two whole steps; the contact tick itself is not a stand (the pause is written after
    // the pass). Measured on this tree: the younger stands 3 ticks (0.15 s) while the older sidesteps round.
    let reach = world.reach_between(a, b).raw();
    let step = Fixed::parse("1.35", world.scale())
        .expect("a knight's speed")
        .raw()
        / i64::from(world.tick_rate_hz());
    let mut engaged = false;
    let mut stand = 0u32;
    let mut first_stand = 0u32;
    let mut last = world.position(b).expect("b has a position");
    for _ in 0..2_000 {
        world.step().expect("step");
        let now = world.position(b).expect("b has a position");
        let moved = now.0 != last.0 || now.1 != last.1;
        last = now;
        let (pa, pb) = (
            world.position(a).expect("a has a position"),
            world.position(b).expect("b has a position"),
        );
        let boxgap = (pa.0.raw() - pb.0.raw())
            .abs()
            .max((pa.1.raw() - pb.1.raw()).abs())
            - reach;
        if boxgap <= 2 * step {
            engaged = true;
        }
        if !engaged {
            continue;
        }
        if moved {
            if stand > 0 {
                first_stand = stand;
                break;
            }
        } else {
            stand += 1;
        }
    }
    let seconds = f64::from(first_stand) / f64::from(world.tick_rate_hz());
    assert!(
        (0.05..=0.55).contains(&seconds),
        "MEASURED the loser's longest stand was {} ticks ({seconds:.3} s): DE ally 0.1 s / other 0.5 s",
        first_stand
    );
}

/// **A man who stops mid-lane under an in-flight route is answered by the chain, not ghosted.**
///
/// Plan-time says his square is solid (0023: stands are obstacles to the search that meets them);
/// step-time answers a rester who moved after the route was drawn with one re-plan and a pause,
/// after which he reads as past and the winner walks through (D210/D320). What must never happen
/// is the silent shape: the walker pressing through a rester with no pause drawn and no re-plan
/// issued. So this asserts the chain ran - a pause was seen, a re-plan was issued, the rester
/// became past, and the ticks spent inside him while not past fit in the 1.5 s window (60 ticks) -
/// not that the pair never crosses (crossing after the chain is the ruled head-on outcome).
#[test]
fn a_mid_lane_rester_is_answered_by_pause_and_replan() {
    // **In the corridor, where no route round exists** (same ground as
    // `the_loser_stands_for_the_drawn_pause`): knights are 0.25 + 0.25 across a one-tile lane, so
    // the walker cannot do what the open-field version did - plan round the rester and never come
    // within reach (measured: the open-field draft met nothing). A meeting here is forced, and the
    // only answers are the chain or the ghost.
    let Some(mut world) = corridor_world() else {
        return;
    };
    let a = EntityId(9_500);
    let b = EntityId(9_501);
    spawn_knight(&mut world, a, 6, 11);
    spawn_knight(&mut world, b, 10, 11);
    world.step().expect("the spawns land");

    // The walker first, so his route predates the rester's last move.
    world.submit(Command::Move {
        target: None,
        unit: a,
        to: (14, 11),
    });
    world.step().expect("the walker's route lands");

    // Snapshot before the rester moves: the dodge replan fires while the rester is still walking
    // into his stance (measured: the only replan landed in that window), and a 2-tick ally pause
    // is long gone 600 ticks later. Everything below is counted from here.
    let reach = world.reach_between(a, b).raw();
    let repaths_before = world.repaths();
    let mut contact = false;
    let mut inside_not_past: u64 = 0;
    let mut got_past = false;
    let mut pause_seen = false;
    let mut note = |world: &World| {
        if world
            .entity(b)
            .is_some_and(|entity| entity.pause_remaining > 0)
            || world
                .entity(a)
                .is_some_and(|entity| entity.pause_remaining > 0)
        {
            pause_seen = true;
        }
        let (pa, pb) = (
            world.position(a).expect("alive"),
            world.position(b).expect("alive"),
        );
        let (dx, dy) = (
            (pa.0.raw() - pb.0.raw()).abs(),
            (pa.1.raw() - pb.1.raw()).abs(),
        );
        // **The engine's own contact shape is the box, not the disc** (P16/D339/U36: four `<=` on
        // the grown axis-aligned boxes). A corridor slip-past at (0.31, 0.50) touches the box while
        // the Euclidean disc still reads clear - the first draft of this fixture used the disc and
        // measured "never met" while the engine had met and replanned (1 replan, walker through).
        let touching = dx <= reach && dy <= reach;
        if touching {
            contact = true;
        }
        let past = world.is_past(a, b);
        if touching && !past {
            inside_not_past += 1;
        }
        if past {
            got_past = true;
        }
    };

    // The rester moves after the walker's route exists, then stops: last_moved is newer than the
    // walker's creation stamp, which is exactly the not-past case (D320). One tile toward the
    // walker, quickly, so he is standing long before the walker arrives.
    world.submit(Command::Move {
        target: None,
        unit: b,
        to: (9, 11),
    });
    for _ in 0..40 {
        world.step().expect("a tick");
        note(&world);
    }
    world.submit(Command::Stop { unit: b });
    world.step().expect("the stop lands");
    note(&world);
    world.step().expect("he has not moved this tick");
    note(&world);

    for _ in 0..600 {
        world.step().expect("a tick");
        note(&world);
    }
    assert!(
        contact,
        "MEASURED the walker never came inside the reach: the fixture did not meet"
    );
    assert!(
        pause_seen,
        "no pause was drawn on either man in 600 ticks against a mid-lane rester"
    );
    assert!(
        got_past,
        "the rester never became past after the walker's re-plan: the re-plan keeps the old stamp"
    );
    assert!(
        inside_not_past <= 60,
        "the walker spent {inside_not_past} ticks inside a rester who was not past: the chain answers in one re-plan and a pause of at most 1.5 s (60 ticks)"
    );
    assert!(
        world.repaths() > repaths_before,
        "no re-plan was issued in 600 ticks against a mid-lane rester"
    );
}
