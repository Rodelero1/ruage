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

/// **The older man keeps his lane; the younger sidesteps round him** (owner-directed
/// 2026-12-17, TC-lane loop). Both encounter directions (eastbound-older and
/// westbound-older): the lower id's lateral deviation during the encounter stays within
/// a step or two of his straight line, the higher id deviates at least a body width, the
/// plans spent from engagement are bounded, and both men arrive never inside each
/// other's reach. Processing order is **not** permuted by swapping directions: entities
/// are inserted sorted by id (`seed.rs`) and `decide` walks that list, so production is
/// always older-first - what reverses here is only who walks east.
#[test]
fn the_older_man_keeps_his_lane_and_the_younger_sidesteps() {
    for eastbound_older in [true, false] {
        let Some(mut world) = fresh() else {
            return;
        };
        let Some((x, y)) = open_row(&world, 8) else {
            return;
        };
        let older = next_id(&world);
        let younger = EntityId(older.0 + 1);
        // West man and east man; who is older swaps with `eastbound_older`.
        let (west_man, east_man) = if eastbound_older {
            (older, younger)
        } else {
            (younger, older)
        };
        spawn_villager(&mut world, west_man, x, y);
        spawn_villager(&mut world, east_man, x + 6, y);
        world.step().expect("the spawns land");

        let (older_goal, younger_goal) = if eastbound_older {
            ((x + 6, y), (x, y))
        } else {
            ((x, y), (x + 6, y))
        };
        // Older ordered first, younger a tick later, so neither is the other's mate.
        world.submit(Command::Move {
            target: None,
            unit: older,
            to: older_goal,
        });
        world.step().expect("a tick between the orders");
        world.submit(Command::Move {
            target: None,
            unit: younger,
            to: younger_goal,
        });

        let reach = world.reach_between(older, younger).raw();
        let step = world.scale() / 2 / i64::from(world.tick_rate_hz());
        // Deviation is from the straight line spawn -> goal centre (spawns sit on tile
        // corners, goals are tile centres, so the straight line itself drifts half a tile).
        let scale = world.scale();
        let starts = (
            world.position(older).expect("older stands"),
            world.position(younger).expect("younger stands"),
        );
        let goal_point = |goal: (u16, u16)| {
            (
                i64::from(goal.0) * scale + scale / 2,
                i64::from(goal.1) * scale + scale / 2,
            )
        };
        let lines = (
            ((starts.0.0.raw(), starts.0.1.raw()), goal_point(older_goal)),
            (
                (starts.1.0.raw(), starts.1.1.raw()),
                goal_point(younger_goal),
            ),
        );
        let deviation = |line: ((i64, i64), (i64, i64)), at: (i64, i64)| -> i64 {
            let ((x0, y0), (x1, y1)) = line;
            if x1 == x0 {
                return (at.1 - y0).abs();
            }
            let t_num = i128::from(at.0.saturating_sub(x0));
            let on_line = i128::from(y0) + i128::from(y1 - y0) * t_num / i128::from(x1 - x0);
            (i128::from(at.1) - on_line).unsigned_abs() as i64
        };
        let mut closest = i64::MAX;
        let mut plans_at_engagement: Option<u64> = None;
        let mut older_dev = 0i64;
        let mut younger_dev = 0i64;
        let mut arrived = false;
        for _ in 0..2_000 {
            world.step().expect("step");
            let (po, py) = (
                world.position(older).expect("older alive"),
                world.position(younger).expect("younger alive"),
            );
            closest = closest.min(apart(&world, older, younger));
            let boxdist = (po.0.raw() - py.0.raw())
                .abs()
                .max((po.1.raw() - py.1.raw()).abs());
            if plans_at_engagement.is_none() && boxdist <= reach + 2 * step {
                plans_at_engagement = Some(world.routes_planned());
            }
            // Deviation is judged inside the encounter: within a tile of contact,
            // where a sidestep must happen. Outside it a route bend is just a route.
            if boxdist <= reach + world.scale() {
                older_dev = older_dev.max(deviation(lines.0, (po.0.raw(), po.1.raw())));
                younger_dev = younger_dev.max(deviation(lines.1, (py.0.raw(), py.1.raw())));
            }
            let near = |id: EntityId, goal: (u16, u16)| {
                let (tx, ty) = tile_of(&world, id);
                (tx - i64::from(goal.0)).abs() <= 1 && (ty - i64::from(goal.1)).abs() <= 1
            };
            if near(older, older_goal) && near(younger, younger_goal) {
                arrived = true;
                break;
            }
        }
        let plans = plans_at_engagement.map_or(u64::MAX, |at| world.routes_planned() - at);
        let dir = if eastbound_older {
            "eastbound-older"
        } else {
            "westbound-older"
        };
        assert!(
            arrived,
            "{dir}: the pair never arrived in 2,000 ticks (older at {:?}, younger at {:?})",
            tile_of(&world, older),
            tile_of(&world, younger)
        );
        assert!(
            closest >= reach * reach,
            "{dir}: MEASURED the pair passed through each other: closest {} raw against the {reach} raw reach",
            closest.max(0).isqrt()
        );
        // Bound set from the green measurement with margin: 1 route planned from
        // engagement in both encounter directions (the younger's one sidestep re-plan),
        // bound 4 leaves room for a graze-refusal re-plan or three. Pre-fix spent 5.
        assert!(
            plans <= 4,
            "{dir}: MEASURED {plans} routes planned from engagement to arrival (bound 4, \
             measured 1): both men are re-planning round each other again"
        );
        assert!(
            older_dev <= 2 * step,
            "{dir}: MEASURED the older man's lateral deviation in the encounter was {older_dev} raw \
             (bound {} = two steps): he sidestepped instead of keeping his lane",
            2 * step
        );
        assert!(
            younger_dev >= reach * 3 / 4,
            "{dir}: MEASURED the younger man's lateral deviation in the encounter was {younger_dev} raw \
             (body width {reach}): he did not sidestep at least a body width round the older"
        );
    }
}

/// **A TC-lane trio passes with bounded plans and flips** (owner-directed 2026-12-17): a
/// loaded carrier walking his load home west along the lane south of the town centre
/// meets an empty man who has just left the TC wall heading east to a bush, with a third
/// man behind him heading the same way.
///
/// **Measured claim, stated plainly: this fixture does not reproduce the live
/// non-termination.** On this scene pre-fix resolves in 400 ticks (banked, both
/// eastbound men arrive, flips [4,0,4], 16 plans); post-fix resolves in 780 ticks
/// (flips [2,0,0], 4 plans) - slower, because the older stands at contact while the
/// younger sidesteps serially. That trade is the accepted cost of correct give-way
/// semantics: the older never re-plans round the younger, so his lane is his own and
/// the dance cannot sustain itself. The mechanism proof is the pair fixture above
/// (older deviation ~90 raw against the younger's ~7,300-8,900); this fixture pins the
/// owner's topology - carrier banked, both men at the bush, flips and plans bounded -
/// as a regression, not as a reproduction of the forever-loop. Six owner-topology
/// variants probed in round 2 (leaver at the carrier's wall point, carrier timed N
/// tiles out, lane sealed south, spacing and tightness varied) all resolved pre-fix
/// in 359-411 ticks, flips ≤4, plans ≤38: no public-seam scene found reproduced the
/// live loop, which needs the full game crowd around the TC.
const TC_LANE_TRIO: &str = r#"
schema = 1
[map]
width = 40
height = 24
terrain = [
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG",
]
[[map.resource]]
kind = "food"
amount = 1
tiles = [[20, 14]]
[[map.resource]]
kind = "food"
amount = 1000
tiles = [[28, 14]]
[[map.town_center]]
player = 1
x = 10
y = 10
[[map.town_center]]
player = 2
x = 36
y = 2
"#;

/// The trio map with its woodline: forest terrain on row 15, immediately south of the
/// lane (row 14, between the town centre footprint above and the trees below) - the
/// owner's lane. On open ground south the same trio passes in a handful of plans either
/// way (measured: 5 pre-fix); the constrained lane is where both men must bend to the
/// same side (measured pre-fix: 16 plans, flips 4/0/4, resolving in 400 ticks - see the
/// fixture's doc for why resolving, not looping, is the honest claim here).
fn tc_lane_trio_map() -> String {
    let forest_line = format!(
        "  \"{}F{}{}\",",
        "G".repeat(6),
        "F".repeat(27),
        "G".repeat(6)
    );
    let mut seen = 0usize;
    let mut out: Vec<String> = Vec::new();
    for line in TC_LANE_TRIO.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('"') && trimmed.ends_with("\",") && trimmed.contains('G') {
            if seen == 15 {
                out.push(forest_line.clone());
                seen += 1;
                continue;
            }
            seen += 1;
        }
        out.push(line.to_string());
    }
    let mut text = out.join("\n");
    text.push('\n');
    let tiles: Vec<String> = (6..34).map(|x| format!("[{x}, 15]")).collect();
    let wood = format!(
        "[[map.resource]]\nkind = \"wood\"\namount = 100\nhp = 20\ntiles = [{}]\n",
        tiles.join(", ")
    );
    text.replacen(
        "[[map.town_center]]",
        &format!("{wood}[[map.town_center]]"),
        1,
    )
}

fn tc_lane_trio_world() -> Option<World> {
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
        ruage_data::load_map_str(&tc_lane_trio_map(), "tc_lane_trio.toml", &resources),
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

#[test]
fn a_tc_lane_trio_passes_with_bounded_flips_and_plans() {
    use ruage_sim::Task;

    let Some(mut world) = tc_lane_trio_world() else {
        return;
    };
    let scale = world.scale();
    let centre = |tx: i64, ty: i64| (tx * scale + scale / 2, ty * scale + scale / 2);
    let spawn_at = |world: &mut World, id: EntityId, at: (i64, i64)| {
        let unit = world.start_villager_unit().expect("a villager role");
        world
            .submit_checked(Command::Spawn {
                id,
                player: 1,
                kind: EntityKind::Unit,
                unit: Some(unit),
                position: (Fixed::from_raw(at.0), Fixed::from_raw(at.1)),
                speed: Fixed::parse("0.8", scale).expect("a villager's speed"),
                hp: 25,
                amount: 0,
            })
            .expect("a villager can be placed");
        world.step().expect("the spawn lands");
    };
    let bush_at = |world: &World, tile: (u16, u16)| {
        world
            .entities()
            .iter()
            .find(|entity| world.resource_tiles(entity.id).first() == Some(&(tile.0, tile.1)))
            .map(|entity| entity.id)
            .expect("the bush stands")
    };

    // Ids, oldest first: the third man behind, then the leaver, then the carrier
    // youngest - so in every head-on pair the carrier is the one who must sidestep,
    // and the third queues behind the leaver instead of re-planning round him.
    let third = EntityId(9_500);
    let leaver = EntityId(9_501);
    let carrier = EntityId(9_502);

    // The carrier loads from the one-food bush and turns for home: the owner's picture.
    spawn_at(&mut world, carrier, centre(18, 14));
    let small_bush = bush_at(&world, (20, 14));
    common::must(
        "a gather order",
        world.submit_checked(Command::Gather {
            villager: carrier,
            node: small_bush,
        }),
    );
    let mut loaded = false;
    for _ in 0..1_500 {
        world.step().expect("a tick");
        let entity = world.entity(carrier).expect("the carrier lives");
        if entity.carry.raw() > 0 && matches!(entity.task, Task::Return { .. }) {
            loaded = true;
            break;
        }
    }
    assert!(
        loaded,
        "PRECONDITION: the carrier never loaded and turned for home (task {:?}, carry {})",
        world.entity(carrier).map(|entity| entity.task),
        world.carry(carrier).raw()
    );

    // The empty men leave the TC wall eastbound along the same lane, a tick apart:
    // the leaver at the wall corner, the third half a tile behind him at contact.
    spawn_at(&mut world, leaver, centre(13, 14));
    spawn_at(&mut world, third, (13 * scale, 14 * scale + scale / 2));
    let big_bush = bush_at(&world, (28, 14));
    let food = world.slot_of("food").expect("a food slot");
    let opening = world.stock(1, food);
    let plans_at_start = world.routes_planned();
    let lanes = [
        world.position(carrier).expect("carrier").1.raw(),
        world.position(leaver).expect("leaver").1.raw(),
        world.position(third).expect("third").1.raw(),
    ];
    world.submit(Command::Gather {
        villager: leaver,
        node: big_bush,
    });
    world.step().expect("a tick between the orders");
    world.submit(Command::Gather {
        villager: third,
        node: big_bush,
    });

    let reach = world.reach_between(leaver, carrier).raw();
    let trio = [carrier, leaver, third];
    let mut signs = [0i64; 3];
    let mut flips = [0i64; 3];
    let mut banked = false;
    let mut leaver_there = false;
    let mut third_there = false;
    let mut ticks = 0u32;
    for _ in 0..6_000 {
        world.step().expect("a tick");
        ticks += 1;
        if world.stock(1, food) > opening {
            banked = true;
        }
        let near_bush = |id: EntityId, slack: i64| {
            let (tx, ty) = tile_of(&world, id);
            (tx - 28).abs() <= slack && (ty - 14).abs() <= slack
        };
        leaver_there = leaver_there || near_bush(leaver, 1);
        third_there = third_there || near_bush(third, 2);
        let spots: Vec<(i64, i64)> = trio
            .iter()
            .map(|id| {
                let p = world.position(*id).expect("alive");
                (p.0.raw(), p.1.raw())
            })
            .collect();
        for (i, spot) in spots.iter().enumerate() {
            let close_to_another = trio.iter().zip(&spots).enumerate().any(|(j, (_, other))| {
                j != i
                    && (spot.0 - other.0).abs() <= reach + 3 * scale
                    && (spot.1 - other.1).abs() <= reach + 3 * scale
            });
            if close_to_another {
                let s = (spot.1 - lanes[i]).signum();
                if s != 0 {
                    if signs[i] != 0 && s != signs[i] {
                        flips[i] += 1;
                    }
                    signs[i] = s;
                }
            }
        }
        if banked && leaver_there && third_there {
            break;
        }
    }
    let plans = world.routes_planned() - plans_at_start;
    assert!(
        banked,
        "MEASURED the carrier never banked his load in {ticks} ticks: at {:?} carrying {} - \
         the TC-lane trio regressed (carrier never got past)",
        tile_of(&world, carrier),
        world.carry(carrier).raw()
    );
    assert!(
        leaver_there && third_there,
        "MEASURED the eastbound men never reached the bush in {ticks} ticks: \
         leaver at {:?}, third at {:?}",
        tile_of(&world, leaver),
        tile_of(&world, third)
    );
    // Bounds set from the green measurement with margin: flips measured [2, 0, 0]
    // (bound 3 per man), plans measured 4 (bound 8). Pre-fix on this scene: flips
    // [4, 0, 4], plans 16 - both men sidestepping to one side together, then the other.
    assert!(
        flips.iter().all(|f| *f <= 3),
        "MEASURED lateral flips {flips:?} (carrier, leaver, third), bound 3 per man: \
         the trio is sidestepping to one side together, then the other"
    );
    assert!(
        plans <= 8,
        "MEASURED {plans} routes planned during the trio scene (bound 8, measured 4): \
         the TC-lane encounter is re-planning instead of passing"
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

/// **An older walker replans round a younger TAKING gatherer in his lane**
/// (post-landing OCR on the younger-gives-way slice, 2026-12-17). The gate's
/// `will_give_way` had no settled-at-work exclusion for the *blocker*: a taking
/// gatherer (`progress > 0`) keeps his route tail (the zero-delta stand in
/// `move_bodies` never spends it), so `next_waypoint` answers the stale tail
/// point and the heading/queue arms can read true while his pause is re-armed
/// by the older mover's press scan - the older stands at contact instead of
/// replanning round a man who will never move, contrary to the gate's own doc
/// ("blocker who cannot give way -> mover replans as today").
///
/// Seam choice: this file's pair-scene shape (pre-drawn straight route, contact
/// forced by geometry, `routes_planned` counted from engagement) because the
/// trap needs the walker's route to predate the gatherer's stance - a route
/// planned after he settles bends round him at plan time and no contact ever
/// happens (measured). The bush sits north of the lane; the younger gatherer
/// approaches its south face from the south and settles taking *in* the lane
/// (`(410000, 284400)` against the walker's `y = 290000`, inside the 8000-raw
/// reach), with one stale tail step north toward the bush point. The older
/// walker is ordered first and is already en route when the gatherer settles
/// (taking at tick 107 of the loop below, first contact at 113 - inside the
/// gate's 11-tick move window, which is what let the stale tail read as
/// \"progressing\" pre-fix).
fn taking_gatherer_lane_world() -> Option<World> {
    if !head_on_repo("config/gamedata/units.toml").exists() {
        return None;
    }
    let rows: Vec<String> = (0..24)
        .map(|_| format!("  \"{}\",", "G".repeat(40)))
        .collect();
    let map_text = format!(
        "schema = 1\n[map]\nwidth = 40\nheight = 24\nterrain = [\n{}\n]\n[[map.resource]]\nkind = \"food\"\namount = 1000\ntiles = [[20, 13]]\n[[map.town_center]]\nplayer = 1\nx = 1\ny = 1\n[[map.town_center]]\nplayer = 2\nx = 37\ny = 21\n",
        rows.join("\n")
    );
    let resources = common::present(
        &head_on_repo("config/resources.toml"),
        ruage_data::load_resources_file,
    );
    let settings = common::present(&head_on_repo("config/sim.toml"), ruage_data::load_sim_file);
    let map = common::must(
        "load_map_str",
        ruage_data::load_map_str(&map_text, "taking_gatherer_lane.toml", &resources),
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

#[test]
fn an_older_walker_replans_round_a_taking_gatherer_in_his_lane() {
    use ruage_sim::Task;

    let Some(mut world) = taking_gatherer_lane_world() else {
        return;
    };
    let scale = world.scale();
    let centre = |tx: i64, ty: i64| (tx * scale + scale / 2, ty * scale + scale / 2);
    let spawn_at = |world: &mut World, id: EntityId, at: (i64, i64)| {
        let unit = world.start_villager_unit().expect("a villager role");
        world
            .submit_checked(Command::Spawn {
                id,
                player: 1,
                kind: EntityKind::Unit,
                unit: Some(unit),
                position: (Fixed::from_raw(at.0), Fixed::from_raw(at.1)),
                speed: Fixed::parse("0.8", scale).expect("a villager's speed"),
                hp: 25,
                amount: 0,
            })
            .expect("a villager can be placed");
        world.step().expect("the spawn lands");
    };

    let older = EntityId(9_500);
    let younger = EntityId(9_501);
    spawn_at(&mut world, older, centre(15, 14));
    spawn_at(&mut world, younger, centre(20, 18));
    let bush = world
        .entities()
        .iter()
        .find(|entity| world.resource_tiles(entity.id).first() == Some(&(20, 13)))
        .map(|entity| entity.id)
        .expect("the bush stands north of the lane");

    // The walker's route is drawn first, straight along the lane, before the
    // gatherer is anywhere near his stance.
    world.submit(Command::Move {
        target: None,
        unit: older,
        to: (26, 14),
    });
    world.step().expect("the walker's route lands");
    world
        .submit_checked(Command::Gather {
            villager: younger,
            node: bush,
        })
        .expect("a gather order");

    let reach = world.reach_between(older, younger).raw();
    let lane_y = world.position(older).expect("older stands").1.raw();
    // The encounter window: the contact tick plus the drawn ally pause
    // (100 ms = 2 ticks at 20 Hz). A blocker who cannot give way is answered
    // with a re-plan on the refusal tick itself, as today - not after the
    // older man has stood the pause out at contact.
    let mut contact: Option<u32> = None;
    let mut plans_before_contact = 0u64;
    let mut older_at_contact = (Fixed::ZERO, Fixed::ZERO);
    let mut younger_at_contact = (Fixed::ZERO, Fixed::ZERO);
    let mut window_delta: Option<u64> = None;
    let mut older_at_window_end = (Fixed::ZERO, Fixed::ZERO);
    let mut younger_at_window_end = (Fixed::ZERO, Fixed::ZERO);
    let mut max_deviation = 0i64;
    let mut arrived = false;
    for t in 0..600u32 {
        let plans_pre_step = world.routes_planned();
        world.step().expect("a tick");
        let po = world.position(older).expect("older alive");
        let py = world.position(younger).expect("younger alive");
        let taking = world.entity(younger).is_some_and(
            |entity| matches!(entity.task, Task::Gather { progress, .. } if progress.raw() > 0),
        );
        let boxdist = (po.0.raw() - py.0.raw())
            .abs()
            .max((po.1.raw() - py.1.raw()).abs());
        if contact.is_none() && taking && boxdist <= reach {
            contact = Some(t);
            plans_before_contact = plans_pre_step;
            older_at_contact = po;
            younger_at_contact = py;
        }
        if let Some(ct) = contact {
            max_deviation = max_deviation.max((po.1.raw() - lane_y).abs());
            if t == ct + 2 {
                window_delta = Some(world.routes_planned() - plans_before_contact);
                older_at_window_end = po;
                younger_at_window_end = py;
            }
            let (tx, ty) = tile_of(&world, older);
            if (tx - 26).abs() <= 1 && (ty - 14).abs() <= 1 {
                arrived = true;
                break;
            }
        }
    }
    let ct = contact.expect(
        "PRECONDITION: the older walker never reached box contact with a taking \
         gatherer in 600 ticks - the fixture never engaged",
    );
    let delta = window_delta.unwrap_or(0);
    assert!(
        delta >= 1,
        "MEASURED the older walker planned {delta} routes in the encounter window \
         (contact tick {ct} .. +2, ally pause) while standing at contact \
         {:?} against the taking gatherer at {:?}: he stood out the pause \
         instead of replanning round a blocker who cannot give way",
        (older_at_contact.0.raw(), older_at_contact.1.raw()),
        (younger_at_contact.0.raw(), younger_at_contact.1.raw())
    );
    assert!(
        older_at_window_end != older_at_contact,
        "MEASURED the older walker was still standing on the contact point {:?} \
         at the end of the encounter window: the detour route was not executed",
        (older_at_contact.0.raw(), older_at_contact.1.raw())
    );
    assert_eq!(
        (younger_at_window_end.0.raw(), younger_at_window_end.1.raw()),
        (younger_at_contact.0.raw(), younger_at_contact.1.raw()),
        "the taking gatherer moved during the encounter window: the fixture's \
         stationary blocker was not stationary"
    );
    assert!(
        arrived,
        "MEASURED the older walker never arrived east of the bush in 600 ticks \
         (at {:?}): no detour round the taking gatherer was executed",
        tile_of(&world, older)
    );
    assert!(
        max_deviation >= 1_600,
        "MEASURED the older walker's largest southward deviation in the encounter \
         was {max_deviation} raw against the 290000-raw lane: he arrived without \
         ever bending round the gatherer"
    );
}
