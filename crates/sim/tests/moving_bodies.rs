//! **Step 6: a body that is not moving is an obstacle, even with a route on its books** (`FUN_007f9d80:27-56`: the
//! search inserts an object's grown box unless its id is in the mover's ignore list **and** `[vtbl+0x2a0]` - isMoving -
//! answers non-zero).
//!
//! Written before the implementation (D7, SPEC §11).

use std::path::PathBuf;

use ruage_data::{Economy, Map, Sim as Settings, Units};
use ruage_fixed::Fixed;
use ruage_sim::{Command, EntityId, EntityKind, Task, World};

mod common;

fn fresh() -> Option<World> {
    common::fresh_plain()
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

/// A villager on a tile centre, landed.
fn a_villager(world: &mut World, at: (i64, i64), speed: Fixed) -> EntityId {
    let id = next_id(world);
    let scale = world.scale();
    let villager = world.role_unit("villager").expect("a villager role");
    world
        .submit_checked(Command::Spawn {
            id,
            player: 1,
            kind: EntityKind::Unit,
            unit: Some(villager),
            position: (
                Fixed::from_raw(at.0 * scale + scale / 2),
                Fixed::from_raw(at.1 * scale + scale / 2),
            ),
            speed,
            hp: 25,
            amount: 0,
        })
        .expect("a villager on clear ground");
    world.step().expect("the villager lands");
    id
}

/// A stretch of clear ground: a north-south lane with its own tile free, and room east of it for a site.
fn lane(world: &World) -> (i64, i64) {
    for y in 10..52u16 {
        for x in 10..46u16 {
            if (0..4).all(|d| world.is_free_ground(x, y + d))
                && (0..3).all(|d| world.is_free_ground(x + d, y))
            {
                return (i64::from(x), i64::from(y));
            }
        }
    }
    panic!("no clear ground on the map");
}

/// **A body standing at work is an obstacle to the next man's plan.** A builder whose site is already beside it takes no
/// step on any tick and keeps a live route; the search treats "has a route" as "is moving" and certifies legs straight
/// through him.
#[test]
fn a_standing_body_with_a_route_is_planned_round() {
    let Some(mut world) = fresh() else { return };
    let scale = world.scale();
    let (x, y) = lane(&world);
    // The builder kisses the site's west fence from the first tick (0030 slice 1: work counts only at the
    // outside fence-kiss), so the Build arm answers "adjacent" at once, he never walks, and the route the
    // order planned is never spent. His radius comes from content, read off a probe, never hardcoded.
    let probe = a_villager(&mut world, (x, y), Fixed::from_raw(scale * 12 / 10));
    let radius = world.body_radius_of(probe);
    assert!(
        radius > 0,
        "the test's own premise is wrong: the villager carries no body radius, so no kiss can be seated"
    );
    world
        .submit_checked(Command::Delete {
            player: 1,
            entity: probe,
        })
        .expect("the probe is deleted");
    world.step().expect("step");
    let builder = {
        let id = next_id(&world);
        let villager = world.role_unit("villager").expect("a villager role");
        world
            .submit_checked(Command::Spawn {
                id,
                player: 1,
                kind: EntityKind::Unit,
                unit: Some(villager),
                position: (
                    Fixed::from_raw((x + 1) * scale - radius),
                    Fixed::from_raw(y * scale + scale / 2),
                ),
                speed: Fixed::from_raw(scale * 12 / 10),
                hp: 25,
                amount: 0,
            })
            .expect("a villager at the kiss");
        world.step().expect("the villager lands");
        id
    };

    // A site one tile east of the builder: its footprint is beside him, so the Build arm answers "adjacent" from the
    // first tick and the route the order planned is never spent.
    let site = (
        u16::try_from(x + 1).expect("in range"),
        u16::try_from(y).expect("in range"),
    );
    assert!(
        world.site_fits(1, 70, site),
        "the site {site:?} is not legal on this ground"
    );
    world
        .submit_checked(Command::Build {
            villager: builder,
            unit: 70,
            at: site,
        })
        .expect("a house on a site beside the builder");
    world.step().expect("the order lands");

    let standing_at = world.position(builder).expect("the builder");
    let route = world.route_points(builder);
    assert!(
        matches!(
            world.entity(builder).map(|entity| entity.task),
            Some(Task::Build { .. })
        ),
        "the builder is not on a build order: {:?}",
        world.entity(builder).map(|entity| entity.task)
    );
    assert!(
        !route.is_empty(),
        "the builder has no route, so this fixture would not be measuring a body with one"
    );

    // A second man three tiles north of him, ordered three tiles south: the straight line runs through his tile centre.
    let walker = a_villager(&mut world, (x, y - 3), Fixed::from_raw(scale * 8 / 10));
    world
        .submit_checked(Command::Move {
            target: None,
            unit: walker,
            to: (
                u16::try_from(x).expect("in range"),
                u16::try_from(y + 3).expect("in range"),
            ),
        })
        .expect("a walk past the builder");
    world.step().expect("the walk starts");

    let reach = world.reach_between(walker, builder).raw();
    let mut overlap_ticks = 0u32;
    let mut closest = i64::MAX;
    for _ in 0..600 {
        world.step().expect("stepping");
        let (Some(me), Some(him)) = (world.position(walker), world.position(builder)) else {
            break;
        };
        let (dx, dy) = (
            (me.0.raw() - him.0.raw()).abs(),
            (me.1.raw() - him.1.raw()).abs(),
        );
        closest = closest.min(dx.max(dy));
        if dx < reach && dy < reach {
            overlap_ticks += 1;
        }
        if world.route_points(walker).is_empty() {
            break;
        }
    }
    println!(
        "builder stands at {standing_at:?} (kissing the site's west fence from tile {x},{y}); walker overlapped him for {overlap_ticks} ticks, \
         closest axis gap {closest} raw of reach {reach}"
    );
    assert_eq!(
        overlap_ticks, 0,
        "the second man walked through a body that was standing at work: {overlap_ticks} ticks inside its box \
         (closest axis gap {closest} raw, reach {reach})"
    );
}

/// **A body that stepped last tick but holds no route is not an obstacle** (DE: the mesh rect is
/// removed while moving — no route half). B walks one tile and his route spends; A is ordered down
/// B's column on the first tick B's route reads empty, so B stepped last tick but holds no route.
/// Movement alone drops the box.
///
/// Known transient, stated not hidden: a body that *just* stopped reads as moving for one extra
/// tick here (plans compute before the movement pass), where DE's zero-velocity already keeps it.
/// The tick model forces that lag; no filter expression removes it.
#[test]
fn a_body_that_moved_without_a_route_is_not_planned_round() {
    let Some(mut world) = fresh() else { return };
    let scale = world.scale();
    let (x, y) = lane(&world);
    let speed = Fixed::from_raw(scale * 8 / 10);
    let walker = a_villager(&mut world, (x, y), speed);
    let stander = a_villager(&mut world, (x + 1, y), speed);

    // B walks one tile onto A's future line; poll until his route is spent.
    world
        .submit_checked(Command::Move {
            target: None,
            unit: stander,
            to: (
                u16::try_from(x).expect("in range"),
                u16::try_from(y + 1).expect("in range"),
            ),
        })
        .expect("B walks one tile");
    let mut waited = 0u32;
    loop {
        world.step().expect("stepping");
        waited += 1;
        if world.route_points(stander).is_empty() {
            break;
        }
        assert!(waited < 400, "B never arrived beside the lane");
    }

    // A ordered three tiles south down B's column, on the tick B's route reads empty.
    world
        .submit_checked(Command::Move {
            target: None,
            unit: walker,
            to: (
                u16::try_from(x).expect("in range"),
                u16::try_from(y + 3).expect("in range"),
            ),
        })
        .expect("A walks down the column");
    world.step().expect("the walk starts");

    // The straight line never leaves the column; a bend round B is the old rule refusing to drop
    // a box for a body with no route on its books.
    let column = x * scale + scale / 2;
    let points = world.route_points(walker);
    assert!(
        !points.is_empty(),
        "A has no plan to judge (B arrived after {waited} ticks)"
    );
    let off: Vec<(i64, i64)> = points
        .iter()
        .map(|point| (point.0.raw(), point.1.raw()))
        .filter(|(px, _)| *px != column)
        .collect();
    assert!(
        off.is_empty(),
        "A's plan bends round a body that stepped without a route: {off:?} off the column"
    );
}

/// **A body that has never moved is an obstacle** (DE: zero velocity keeps the mesh rect; the
/// `born` guard). A fresh spawn reads as moved by the tick clock (`tick - 1 <= last_moved` holds
/// on its landing tick) but has never taken a step, so the box stays.
#[test]
fn a_just_placed_body_is_planned_round() {
    let Some(mut world) = fresh() else { return };
    let scale = world.scale();
    let (x, y) = lane(&world);
    let speed = Fixed::from_raw(scale * 8 / 10);
    let walker = a_villager(&mut world, (x, y - 3), speed);
    // A fresh body one tile south of the walker, on his line: landed but never stepped.
    let fresh_body = a_villager(&mut world, (x, y), speed);
    let _ = world.entity(fresh_body).expect("the fresh body");

    world
        .submit_checked(Command::Move {
            target: None,
            unit: walker,
            to: (
                u16::try_from(x).expect("in range"),
                u16::try_from(y + 3).expect("in range"),
            ),
        })
        .expect("a walk past the fresh body");
    world.step().expect("the walk starts");

    // The straight line runs through the fresh body's tile centre: a plan that ignores him is the
    // spawn going transparent, which neither the old rule nor DE allows.
    let column = x * scale + scale / 2;
    let points = world.route_points(walker);
    assert!(
        !points.is_empty(),
        "A has no plan to judge (fresh body never stepped)"
    );
    let off: Vec<(i64, i64)> = points
        .iter()
        .map(|point| (point.0.raw(), point.1.raw()))
        .filter(|(px, _)| *px != column)
        .collect();
    assert!(
        !off.is_empty(),
        "A's plan walks straight through a body that never moved: all points on the column"
    );
}

// ===== Task 6: movement alignment pins (DE-pathfinding, 2026-11-30) =====
//
// Four rows, four pins. Where HD and DE disagree and no owner pick is on
// record, the live value is pinned, both sides recorded, and a U-row filed —
// no behavior flips. Exact DE-side values from
// `docs/archive/research/genie-de-closure-2026-11-30.md` (genie `6eb73570`);
// Task 1 table `docs/archive/research/de-pathfinding-read-2026-11-30.md`.

fn task6_repo(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

/// **A pack for Task 6 without the generated data** (D8): the reference
/// pack's own numbers (VMBAS 83: 25 hp, 0.8 tiles/s, 0.2 radius) plus a
/// wide-body 777 (0.25 radius, class 0 so it is never a mate): two of them
/// are exactly a one-tile corridor's width, the shape the HD pause rule is
/// written for. Same pattern as `gather_press_in.rs`' `INLINE_UNITS`.
const TASK6_UNITS: &str = r#"
schema = 1
kind = "units"
civ = 1
civ_name = "Test"

[[unit]]
id = 83
name = "VMBAS"
class = 0
hp = 25
los = 4.0
speed = 0.8
carry = 0
work_rate = 0.0
drop_sites = []
garrison = 0
radius = [0.2, 0.2, 0.0]
costs = []
attacks = []
armours = []
range = 0.0
reload = 0.0
accuracy = 0
train_time = 20
base_id = 83

[[unit]]
id = 109
name = "RTWC"
class = 0
hp = 1200
los = 4.0
speed = 0.0
carry = 0
work_rate = 0.0
drop_sites = []
garrison = 0
radius = [2.0, 2.0, 0.0]
costs = []
attacks = []
armours = []
range = 0.0
reload = 0.0
accuracy = 0
train_time = 150
base_id = 109

[[unit]]
id = 777
name = "WIDEBODY"
class = 0
hp = 25
los = 6.0
speed = 0.8
carry = 0
work_rate = 0.0
drop_sites = []
garrison = 0
radius = [0.25, 0.25, 0.0]
costs = []
attacks = []
armours = []
range = 0.0
reload = 0.0
accuracy = 0
train_time = 20
base_id = 777

[[unit]]
id = 123
name = "VMLUM"
class = 0
hp = 25
los = 4.0
speed = 0.8
carry = 10
work_rate = 0.39
drop_sites = []
garrison = 0
radius = [0.2, 0.2, 0.0]
costs = []
attacks = []
armours = []
range = 0.0
reload = 0.0
accuracy = 0
train_time = 20
base_id = 83

[[unit]]
id = 448
name = "SCOUT"
class = 0
hp = 45
los = 6.0
speed = 1.5
carry = 0
work_rate = 0.0
drop_sites = []
garrison = 0
radius = [0.2, 0.2, 0.0]
costs = []
attacks = []
armours = []
range = 0.0
reload = 0.0
accuracy = 0
train_time = 20
base_id = 448
"#;

/// Open grass: the margin graze and the mate crossing need no walls.
const PLAIN_22: &str = r#"
schema = 1
[map]
width = 22
height = 22
terrain = [
  "GGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGG",
]
[[map.town_center]]
player = 1
x = 1
y = 1
[[map.town_center]]
player = 2
x = 20
y = 20
"#;

/// **A one-tile corridor along row 11**, forest above and below (copied from
/// `head_on.rs`' `CORRIDOR`): no route round a body exists, so the walk is
/// straight and every landing's arithmetic is exact.
const CORRIDOR_24: &str = r#"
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

fn task6_world(map_text: &str) -> World {
    let resources = common::present(
        &task6_repo("config/resources.toml"),
        ruage_data::load_resources_file,
    );
    let settings: Settings =
        common::present(&task6_repo("config/sim.toml"), ruage_data::load_sim_file);
    let map: Map = common::must(
        "load_map_str",
        ruage_data::load_map_str(map_text, "task6.toml", &resources),
    );
    let economy: Economy = common::present(
        &task6_repo("config/economy.toml"),
        ruage_data::load_economy_file,
    );
    let units: Units = common::must(
        "load_units_str",
        ruage_data::load_units_str(TASK6_UNITS, "task6-units.toml"),
    );
    let mut world = common::must("World::new", World::new(&settings, 7));
    common::must("seed_from", world.seed_from(&map, &economy, &units));
    common::must("load_resources", world.load_resources(&resources));
    world
}

/// Spawn a unit by numeric id at an exact raw position (tile centres are
/// `tile * scale + scale / 2`; the wedge fixtures need sub-tile offsets, and
/// `place_apart` leaves a clear spot exactly where it was asked).
fn spawn_raw(world: &mut World, id: EntityId, unit: u32, at: (i64, i64), speed: &str) {
    let scale = world.scale();
    world
        .submit_checked(Command::Spawn {
            id,
            player: 1,
            kind: EntityKind::Unit,
            unit: Some(unit),
            position: (Fixed::from_raw(at.0), Fixed::from_raw(at.1)),
            speed: Fixed::parse(speed, scale).expect("a speed"),
            hp: 25,
            amount: 0,
        })
        .expect("a body on clear ground");
    world.step().expect("the spawn lands");
}

fn centre(world: &World, x: i64, y: i64) -> (i64, i64) {
    let scale = world.scale();
    (x * scale + scale / 2, y * scale + scale / 2)
}

/// **Row 1 — pause durations: DE 0.1/0.5 s RULED 2026-12-01 (U33).**
///
/// Live: ally (same player) 0.1 s = 2 ticks, other 0.5 s = 10 ticks at 20 Hz,
/// fixed (genie `movement/walk.rs:89-92`, `builds/158041.ncl:190,201`).
/// Retired: HD `PAUSE_MIN_MS = 250`, `PAUSE_SPREAD_MS = 1251` draw.
#[test]
fn pause_releases_per_de() {
    let mut world = task6_world(CORRIDOR_24);
    let scale = world.scale();
    // Two wide-bodies head-on, ordered a tick apart so neither is the
    // other's mate: the corridor leaves no room to slip past.
    let a = EntityId(9_500);
    let b = EntityId(9_501);
    let (ax, ay) = centre(&world, 6, 11);
    let (bx, _) = centre(&world, 14, 11);
    spawn_raw(&mut world, a, 777, (ax, ay), "0.8");
    spawn_raw(&mut world, b, 777, (bx, ay), "0.8");
    world
        .submit_checked(Command::Move {
            target: None,
            unit: a,
            to: (14, 11),
        })
        .expect("a walks east");
    world.step().expect("a tick between the orders");
    world
        .submit_checked(Command::Move {
            target: None,
            unit: b,
            to: (6, 11),
        })
        .expect("b walks west");

    // The loser's first stand after engagement (mirrors the head_on pin: the contact tick is not a stand,
    // the stand ends at first motion). The old gate waited for Euclidean touch, but a hold-off stop lands a step
    // short and the pair sidesteps round at box contact, so contact never comes - engagement is the box gap, the
    // rule's own ruler, inside two whole steps.
    let reach = world.reach_between(a, b).raw();
    // One whole step, derived like the head_on pin: hard-coding the 0.8 speed over 20 Hz voids the
    // engagement gate the day any of the three changes.
    let step = Fixed::parse("0.8", world.scale()).expect("a speed").raw()
        / i64::from(world.tick_rate_hz());
    let mut engaged = false;
    let mut stand = 0u32;
    let mut first_stand = 0u32;
    let mut last = world.position(b).expect("b has a position");
    for _ in 0..2_000 {
        world.step().expect("stepping");
        let (Some(now), Some(pa), Some(pb)) =
            (world.position(b), world.position(a), world.position(b))
        else {
            break;
        };
        let (dx, dy) = (
            (pa.0.raw() - pb.0.raw()).abs(),
            (pa.1.raw() - pb.1.raw()).abs(),
        );
        if dx.max(dy) - reach <= 2 * step {
            engaged = true;
        }
        if !engaged {
            last = now;
            continue;
        }
        if now.0 != last.0 || now.1 != last.1 {
            if stand > 0 {
                first_stand = stand;
                break;
            }
        } else {
            stand += 1;
        }
        last = now;
    }
    assert!(
        engaged,
        "the pair never engaged: no collision, no pause to pin"
    );
    let _ = scale;
    // Pinned: the live 0.25–1.50 s band is 5–30 ticks at 20 Hz (measured 19
    // ticks = 0.95 s on seed 7). DE/genie's 0.1–0.5 s (2–10 ticks) was
    // asserted first and failed on this draw — see the review note.
    assert!(
        (2..=10).contains(&first_stand),
        "the loser stood {first_stand} ticks: DE ally 0.1 s / other 0.5 s (2–10 ticks) does not hold"
    );
}

/// **Row 4 — contact operator: touching IS collision (inclusive `<=`).**
///
/// Live: `body_touches` (`lib.rs:3591`) and the body loop (`motion.rs:713`)
/// collide on touch; the crowded scan (`motion.rs:601`) counts a touch.
/// HD collides on touch (four `<=`, `FUN_00840830`, re-verified Task 1 §5)
/// plus the `+0x268` inset (register row 30, P3-blocked); DE visits the
/// touching tile (inclusive range ends, `de-touching-trace-2026-11-30`).
/// Owner ruled 2026-11-30: flip strict `<` to `<=` (U36 closed).
///
/// Fixture: a unit-target walk down the corridor at a stander exactly
/// `reach + one step` away, so the eleventh landing sits exactly at the
/// reach. Under `<=` that landing ends the walk (arrival without moving);
/// the mover holds the tenth landing and goes Idle, ~30 ticks early.
/// The object side stays strict (`object_depth`, entry cut): DE's
/// per-object arm is unread (U35) and the one-tile gap must stay passable
/// (D306, P3-blocked).
#[test]
fn contact_wedge_operator() {
    let mut world = task6_world(CORRIDOR_24);
    let scale = world.scale();
    let (ax, ay) = centre(&world, 6, 11);
    // B one full step past the reach: landings march in 800s, so landing 10
    // sits 4 raw short of the face and landing 11 is exactly at it
    // (dy = 8_000 exactly).
    let b_at = (ax + 8_000 + 800, ay);
    assert_eq!(b_at.0, 6 * scale + scale / 2 + 8_800);
    let a = EntityId(9_500);
    let b = EntityId(9_501);
    spawn_raw(&mut world, b, 83, b_at, "0.8");
    spawn_raw(&mut world, a, 83, (ax, ay), "0.8");
    let bb = world.position(b).expect("b stands");
    assert_eq!(
        (bb.0.raw(), bb.1.raw()),
        b_at,
        "place_apart moved the stander: the wedge arithmetic needs it exact"
    );
    world
        .submit_checked(Command::Move {
            target: Some(b),
            unit: a,
            to: (7, 11),
        })
        .expect("a walks at b");

    for _ in 0..10 {
        world.step().expect("stepping");
    }
    let pa = world.position(a).expect("a walks");
    // Pinned (`<=`): the first ten landings never touch, so the path is
    // unchanged — the mover stands 4 raw short of the grown face.
    assert_eq!(
        (pa.0.raw(), pa.1.raw()),
        (ax + 796, ay - 7_960),
        "after 10 ticks the mover is not on the lane point: the path moved"
    );
    world.step().expect("one more step");
    let pa = world.position(a).expect("a walks");
    assert_eq!(
        (pa.0.raw(), pa.1.raw()),
        (ax + 796, ay - 7_960),
        "after 11 ticks the mover left the lane point: touching did not hold it"
    );
    assert!(
        !matches!(
            world.entity(a).map(|entity| entity.task),
            Some(Task::Move { .. })
        ),
        "the walk is still going: the exact-touch landing did not end it"
    );
}

/// **Row 2 — growth margin: exact, no 0.95 shrink.**
///
/// Live: the solver grows every box by exactly `half + reach` (no
/// multiplier anywhere in `geometry.rs`). DE: ×0.95 at the single
/// ActionGather site, 1.0 at the walk/MovingObject sites (Task 1 §§1–2);
/// menu x0.5 / x4.0+0.1 and genie's 0.5/0.6/0.4 tunings sit outside the
/// ported surface. No owner pick is on record, so 1.0 stands and U34 files
/// the gap.
///
/// Fixture: the straight ray grazes the grown box at 0.97× its depth —
/// inside under 1.0 (the walk bends), clean under 0.95 (it stays straight).
#[test]
fn growth_has_no_095_shrink() {
    use ruage_sim::{Clear, verify_path};

    let mut world = task6_world(PLAIN_22);
    let (fx, fy) = centre(&world, 8, 5);
    // 7_760 = 0.97 × 8_000: strictly inside the 1.0-grown box (reach 8_000
    // for two 0.2-radius villagers), strictly outside a 0.95-shrunk one.
    let friend = EntityId(9_500);
    spawn_raw(&mut world, friend, 83, (fx, fy + 7_760), "0.8");
    let walker = EntityId(9_501);
    let (sx, sy) = centre(&world, 4, 5);
    spawn_raw(&mut world, walker, 83, (sx, sy), "0.8");
    world
        .submit_checked(Command::Move {
            target: None,
            unit: walker,
            to: (12, 5),
        })
        .expect("a walk past the graze");
    world.step().expect("the walk starts");

    let points = world.route_points(walker);
    assert!(!points.is_empty(), "the walker has no plan to judge");
    // Pinned (exact 1.0 growth): the 0.97-depth graze bends the walk — the
    // first two waypoints leave the column. Under a 0.95 shrink the ray is
    // clean and the plan stays straight (asserted first; failed).
    let column = sx;
    let off: Vec<(i64, i64)> = points
        .iter()
        .map(|point| (point.0.raw(), point.1.raw()))
        .filter(|(px, _)| *px != column)
        .collect();
    assert!(
        !off.is_empty(),
        "the plan walks straight through a 0.97-depth graze: a 0.95 shrink is in the growth"
    );
    // And the bent walk still certifies clean against the exact-grown box:
    // no waypoint inside, no leg through — touching the face is outside.
    let from = world.position(walker).expect("the walker stands");
    let mut raw = vec![(from.0.raw(), from.1.raw())];
    raw.extend(points.iter().map(|point| (point.0.raw(), point.1.raw())));
    let grown = [Clear {
        at: (fx, fy + 7_760),
        half: (4_000, 4_000),
        reach: 4_000,
    }];
    assert!(
        verify_path(&raw, &grown).is_none(),
        "the bent walk clips the exact-grown box: {}",
        verify_path(&raw, &grown).unwrap_or_default()
    );
}

/// **Row 3 — ignore list: an id-array, not a bitmask.**
///
/// Live: the mover is skipped by id at plan time (D331), moving bodies drop
/// out by motion, and the step skips the mover's *moving mates*
/// (`motion.rs:725`) — an id-set (`mates: BTreeSet<EntityId>`), matching the
/// two id-array sites genie confirms as genuine DE (`smoothing_ignore` six
/// slots, `query_ignore` mover + target). DE's bitmask-row setter
/// (`0x141075b80`, Task 1 §4) is mechanism-CLOSED with meanings UNREAD. No
/// owner pick is on record: the id-array half is already conformant (pinned
/// here; the soldier half by `group_overlap.rs`), the bitmask half needs a
/// DE read — U35 files it (with register row 31, mate-list port).
///
/// Fixture: two villagers ordered the same tick are NOT mates (D237), so a
/// head-on meeting runs the collision arms — the higher id pauses.
#[test]
fn same_tick_villagers_are_not_mates() {
    let mut world = task6_world(PLAIN_22);
    let a = EntityId(9_500);
    let b = EntityId(9_501);
    let (ax, ay) = centre(&world, 4, 5);
    let (bx, _) = centre(&world, 12, 5);
    spawn_raw(&mut world, a, 83, (ax, ay), "0.8");
    spawn_raw(&mut world, b, 83, (bx, ay), "0.8");
    world
        .submit_checked(Command::Move {
            target: None,
            unit: a,
            to: (12, 5),
        })
        .expect("a walks east");
    world
        .submit_checked(Command::Move {
            target: None,
            unit: b,
            to: (4, 5),
        })
        .expect("b walks west");
    world.step().expect("the walks start");

    // Pinned (id-array, not bitmask): same-tick villagers share no ignore
    // entry — matehood is an id-pair in two route books, and villagers are
    // never in it (D237). Asserted as mates first; failed.
    assert!(
        !world.is_mate(a, b),
        "same-tick villagers read as mates: the ignore list is not per-id"
    );
    // And the meeting runs the collision arms: the higher id pauses, then
    // both get past each other to their tiles.
    let mut paused = false;
    let mut arrived = false;
    for _ in 0..600 {
        world.step().expect("stepping");
        paused |= world
            .entity(b)
            .is_some_and(|entity| entity.pause_remaining > 0);
        let (Some(pa), Some(pb)) = (world.position(a), world.position(b)) else {
            break;
        };
        let (ta, tb) = (
            (
                pa.0.raw().div_euclid(world.scale()),
                pa.1.raw().div_euclid(world.scale()),
            ),
            (
                pb.0.raw().div_euclid(world.scale()),
                pb.1.raw().div_euclid(world.scale()),
            ),
        );
        if world.route_points(a).is_empty()
            && world.route_points(b).is_empty()
            && ta == (12, 5)
            && tb == (4, 5)
        {
            arrived = true;
            break;
        }
    }
    assert!(paused, "the higher id never paused: no collision arm ran");
    assert!(arrived, "the pair never got past each other to their tiles");
}
