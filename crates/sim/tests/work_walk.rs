//! Work walks are walks. A gatherer ordered past a stander goes round, never through.
//!
//! RED for ADR 0026 (single walk, formation only): D52's work-goal exemption lets
//! gather/build/return press through standing bodies. One walk refuses the deeper
//! press for every task; only moving formation mates are skipped.

use std::path::PathBuf;

use ruage_data::{Economy, Map, Sim as Settings, Units};
use ruage_fixed::Fixed;
use ruage_sim::{Command, EntityId, EntityKind, Task, World};

mod common;

fn repo(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

// Open ground, one bush east. Walker west, stander on the straight line.
const MAP: &str = r#"
schema = 1
[map]
width = 18
height = 14
terrain = [
  "GGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGG",
]
[[map.resource]]
kind = "food"
amount = 200
hp = 200
tiles = [[12,6]]
[[map.town_center]]
player = 1
x = 2
y = 12
[[map.town_center]]
player = 2
x = 16
y = 1
"#;

// A one-tile corridor along row 4, tree walls above and below (footprint.rs'
// shape): no route round a body exists, so the walk is straight. The bush
// stands past the corridor's east end, squarely on the lane.
const CORRIDOR_MAP: &str = r#"
schema = 1
[map]
width = 16
height = 9
terrain = [
  "GGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGG",
  "FFFFFFFFFFFFFFFF",
  "GGGGGGGGGGGGGGGG",
  "FFFFFFFFFFFFFFFF",
  "GGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGG",
]
[[map.resource]]
kind = "wood"
amount = 100
hp = 0
tiles = [[2,3],[3,3],[4,3],[5,3],[6,3],[7,3],[8,3],[9,3],[10,3],[11,3],[12,3],[13,3]]
[[map.resource]]
kind = "wood"
amount = 100
hp = 0
tiles = [[2,5],[3,5],[4,5],[5,5],[6,5],[7,5],[8,5],[9,5],[10,5],[11,5],[12,5],[13,5]]
[[map.resource]]
kind = "food"
amount = 200
hp = 200
tiles = [[14,4]]
[[map.town_center]]
player = 1
x = 1
y = 7
[[map.town_center]]
player = 2
x = 14
y = 7
"#;

fn world_of(map_text: &str) -> Option<World> {
    let units_file = repo("config/gamedata/units.toml");
    if !units_file.exists() {
        return None;
    }
    let resources = common::present(
        &repo("config/resources.toml"),
        ruage_data::load_resources_file,
    );
    let settings: Settings = common::present(&repo("config/sim.toml"), ruage_data::load_sim_file);
    let map: Map = common::must(
        "load_map_str",
        ruage_data::load_map_str(map_text, "work_walk.toml", &resources),
    );
    let economy: Economy =
        common::present(&repo("config/economy.toml"), ruage_data::load_economy_file);
    let units: Units = common::must("load_units_file", ruage_data::load_units_file(&units_file));
    let mut world = common::must("World::new", World::new(&settings, 7));
    common::must("seed_from", world.seed_from(&map, &economy, &units));
    common::must("load_resources", world.load_resources(&resources));
    Some(world)
}

/// A gatherer funneled down a corridor never stacks through the stander in it.
/// No-room shape: tree walls leave no route round, so plan and replan come
/// back straight. The stander stops mid-corridor after the plan drops him,
/// the retreat replan fresh-stamps past him, the spent route pushes straight
/// back into him.
///
/// PINNED, no longer ignored: the 0024 liveness half has landed behind it.
#[test]
fn a_corridor_gatherer_is_never_inside_the_stander_in_it() {
    let Some(mut world) = world_of(CORRIDOR_MAP) else {
        return;
    };
    let scale = world.scale();
    let node = world
        .entities()
        .iter()
        .filter(|entity| matches!(entity.kind, EntityKind::Resource(_)))
        .max_by_key(|entity| entity.position.0.raw())
        .map(|entity| entity.id)
        .expect("a bush past the corridor's east end");
    let villager = world.role_unit("villager").expect("villager");
    let at = |tx: i64| {
        (
            Fixed::from_raw(tx * scale + scale / 2),
            Fixed::from_raw(4 * scale + scale / 2),
        )
    };
    // Walker west of the corridor mouth at full pace; stander inside, slow,
    // ordered east first so he is moving when the gather lands (dropped from
    // the plan, order accepted straight) and stops mid-corridor at (8,4).
    let (wx, wy) = at(1);
    let walker = EntityId(9_501);
    world
        .submit_checked(Command::Spawn {
            id: walker,
            player: 1,
            kind: EntityKind::Unit,
            unit: Some(villager),
            position: (wx, wy),
            speed: Fixed::parse("0.8", scale).expect("a speed"),
            hp: 25,
            amount: 0,
        })
        .expect("walker spawns");
    let (ex, ey) = at(5);
    let stander = EntityId(9_502);
    world
        .submit_checked(Command::Spawn {
            id: stander,
            player: 1,
            kind: EntityKind::Unit,
            unit: Some(villager),
            position: (ex, ey),
            speed: Fixed::parse("0.4", scale).expect("a speed"),
            hp: 25,
            amount: 0,
        })
        .expect("stander spawns");
    world.step().expect("the spawns land");

    world.submit(Command::Move {
        target: None,
        unit: stander,
        to: (8, 4),
    });
    // A tick for the stander's route to exist: at the gather's plan he is
    // moving, so the plan drops him and the order is accepted straight.
    world.step().expect("the stander walks");
    world
        .submit_checked(Command::Gather {
            villager: walker,
            node,
        })
        .expect("a gather order");

    let reach = world.reach_between(walker, stander).raw();
    let mut deepest: Option<(i64, i64, i64)> = None;
    let mut max_depth = i64::MIN;
    for tick in 0..2_500 {
        world.step().expect("step");
        let (a, b) = (
            world.position(walker).expect("alive"),
            world.position(stander).expect("alive"),
        );
        let (dx, dy) = (a.0.raw() - b.0.raw(), a.1.raw() - b.1.raw());
        // Strict box: touching the grown face is the certified graze, not a stack.
        if dx.abs() < reach && dy.abs() < reach {
            let depth = (reach - dx.abs()).min(reach - dy.abs());
            if depth > max_depth {
                max_depth = depth;
                deepest = Some((tick, dx, dy));
            }
        }
    }
    assert!(
        deepest.is_none(),
        "STACK the corridor gather ground through the stander (reach {reach}): {:?}",
        deepest
    );
}

/// A queue stood mid-route retargets to a free same-kind source in reach.
/// No-bend shape: tree walls leave no way round the stander, so the walker
/// holds contact mid-corridor, tiles short of the bush and never at it. His
/// order-time leg spends early on the straight lane, so the 40-count that
/// moves him off the blocked node is fed by refused stands and the spent
/// route together. Without the arm he stands at contact to the end of the
/// window.
///
/// Pins the mid-route 40-count arm (SPEC §11, D7): watched RED with the arm
/// disabled (stands on the blocked bush to 800 ticks), GREEN with it (on the
/// free bush inside 800). The `refused` half specifically is not isolated by
/// this pin — it fires ~1% of the arm's trigger ticks on the acceptance match
/// (755 of 62,484, same-course counters), and the pin holds either way.
#[test]
fn a_mid_route_queue_retargets_to_a_free_source_in_reach() {
    let Some(mut world) = world_of(QUEUE_MAP) else {
        return;
    };
    let scale = world.scale();
    let bush = |tx: u16, ty: u16| {
        world
            .entities()
            .iter()
            .filter(|entity| matches!(entity.kind, EntityKind::Resource(_)))
            .filter(|entity| world.resource_tiles(entity.id).first() == Some(&(tx, ty)))
            .map(|entity| entity.id)
            .next()
            .expect("a bush where the map puts one")
    };
    let east = bush(14, 4);
    let free = bush(4, 2);
    assert_ne!(east, free, "a blocked bush and a free bush are needed");
    let villager = world.role_unit("villager").expect("villager");
    let at = |tx: i64| {
        (
            Fixed::from_raw(tx * scale + scale / 2),
            Fixed::from_raw(4 * scale + scale / 2),
        )
    };
    // Walker a tile behind the stander at full pace; stander inside, slow,
    // ordered east first so he is moving when the gather lands, then stopped
    // mid-corridor squarely on the lane. Contact comes ~30 ticks in with a
    // dozen tiles of route still ahead of the walker.
    let (wx, wy) = at(6);
    let walker = EntityId(9_501);
    world
        .submit_checked(Command::Spawn {
            id: walker,
            player: 1,
            kind: EntityKind::Unit,
            unit: Some(villager),
            position: (wx, wy),
            speed: Fixed::parse("0.8", scale).expect("a speed"),
            hp: 25,
            amount: 0,
        })
        .expect("walker spawns");
    let (ex, ey) = at(7);
    let stander = EntityId(9_502);
    world
        .submit_checked(Command::Spawn {
            id: stander,
            player: 1,
            kind: EntityKind::Unit,
            unit: Some(villager),
            position: (ex, ey),
            speed: Fixed::parse("0.4", scale).expect("a speed"),
            hp: 25,
            amount: 0,
        })
        .expect("stander spawns");
    world.step().expect("the spawns land");

    world.submit(Command::Move {
        target: None,
        unit: stander,
        to: (8, 4),
    });
    world.step().expect("the stander walks");
    world
        .submit_checked(Command::Gather {
            villager: walker,
            node: east,
        })
        .expect("a gather order");
    // The queue forms mid-corridor, tiles short of the bush: the walker is
    // never at it, and the 40-count moves him off after forty refused ticks
    // (either half of the trigger feeds it here).
    let mut retargeted = None;
    for _ in 0..800 {
        world.step().expect("step");
        if let Some(Task::Gather { node, .. }) = world.entity(walker).map(|entity| entity.task)
            && node == free
        {
            retargeted = Some(world.tick());
            break;
        }
    }
    assert!(
        retargeted.is_some(),
        "the queued walker never left for the free bush in 800 ticks: {:?} at {:?}",
        world.entity(walker).map(|entity| entity.task),
        world.position(walker),
    );
}

// A one-tile corridor along row 4, tree walls above and below, a bush past
// the east end — and a free bush of the same kind north-west of the mouth,
// in reach of a walker queued mid-corridor but never on his straight route.
const QUEUE_MAP: &str = r#"
schema = 1
[map]
width = 16
height = 9
terrain = [
  "GGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGG",
  "FFFFFFFFFFFFFFFF",
  "GGGGGGGGGGGGGGGG",
  "FFFFFFFFFFFFFFFF",
  "GGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGG",
]
[[map.resource]]
kind = "wood"
amount = 100
hp = 0
tiles = [[2,3],[3,3],[4,3],[5,3],[6,3],[7,3],[8,3],[9,3],[10,3],[11,3],[12,3],[13,3]]
[[map.resource]]
kind = "wood"
amount = 100
hp = 0
tiles = [[2,5],[3,5],[4,5],[5,5],[6,5],[7,5],[8,5],[9,5],[10,5],[11,5],[12,5],[13,5]]
[[map.resource]]
kind = "food"
amount = 200
hp = 200
tiles = [[14,4]]
[[map.resource]]
kind = "food"
amount = 200
hp = 200
tiles = [[4,2]]
[[map.town_center]]
player = 1
x = 1
y = 7
[[map.town_center]]
player = 2
x = 14
y = 7
"#;
/// Stale-route shape, mirroring the plain-walk pin: the stander is walking when
/// the gather order lands (so the plan drops him), then stops squarely on the
/// lane. First contact replans with a fresh stamp; after that the stopped man
/// reads as past. The plain-walk arm holds regardless - work walks have no such
/// arm (D52), so the penetration is walked through. RED for ADR 0026.
#[test]
fn a_stale_route_gatherer_is_never_inside_the_body_it_meets() {
    let Some(mut world) = world_of(MAP) else {
        return;
    };
    let scale = world.scale();
    let node = world
        .entities()
        .iter()
        .find(|entity| matches!(entity.kind, EntityKind::Resource(_)))
        .map(|entity| entity.id)
        .expect("a bush at (12,6)");
    let villager = world.role_unit("villager").expect("villager");
    let at = |tx: i64| {
        (
            Fixed::from_raw(tx * scale + scale / 2),
            Fixed::from_raw(6 * scale + scale / 2),
        )
    };
    // Walker west, sitter east and about to walk west across the lane.
    let (wx, wy) = at(7);
    let walker = EntityId(9_501);
    world
        .submit_checked(Command::Spawn {
            id: walker,
            player: 1,
            kind: EntityKind::Unit,
            unit: Some(villager),
            position: (wx, wy),
            speed: Fixed::parse("0.8", scale).expect("a speed"),
            hp: 25,
            amount: 0,
        })
        .expect("walker spawns");
    let (ex, ey) = at(11);
    let sitter = EntityId(9_502);
    world
        .submit_checked(Command::Spawn {
            id: sitter,
            player: 1,
            kind: EntityKind::Unit,
            unit: Some(villager),
            position: (ex, ey),
            speed: Fixed::parse("0.8", scale).expect("a speed"),
            hp: 25,
            amount: 0,
        })
        .expect("sitter spawns");
    world.step().expect("the spawns land");

    // Sitter walks west first: moving at the gather order, so dropped from it.
    world.submit(Command::Move {
        target: None,
        unit: sitter,
        to: (9, 6),
    });
    // Walker ordered to gather east, straight through the lane the sitter stops on.
    world
        .submit_checked(Command::Gather {
            villager: walker,
            node,
        })
        .expect("a gather order");

    let reach = world.reach_between(walker, sitter).raw();
    let mut deepest: Option<(i64, i64, i64)> = None;
    let mut max_depth = i64::MIN;
    for tick in 0..2_500 {
        world.step().expect("step");
        let (a, b) = (
            world.position(walker).expect("alive"),
            world.position(sitter).expect("alive"),
        );
        let (dx, dy) = (a.0.raw() - b.0.raw(), a.1.raw() - b.1.raw());
        // Strict box: touching the grown face is the certified graze, not a stack.
        if dx.abs() < reach && dy.abs() < reach {
            let depth = (reach - dx.abs()).min(reach - dy.abs());
            if depth > max_depth {
                max_depth = depth;
                deepest = Some((tick, dx, dy));
            }
        }
    }
    assert!(
        deepest.is_none(),
        "STACK the stale gather route ground through the body it met (reach {reach}): {:?}",
        deepest
    );
    // The sitter stopped where ordered, on the lane.
    let (stx, sty) = {
        let p = world.position(sitter).expect("alive");
        (p.0.raw().div_euclid(scale), p.1.raw().div_euclid(scale))
    };
    assert!(
        (stx - 9).abs() <= 1 && (sty - 6).abs() <= 1,
        "the sitter never stopped on the lane: {stx} {sty}"
    );
}

/// A gatherer ordered past a standing friendly villager never goes strictly inside it.
#[test]
fn a_gatherer_is_never_inside_a_standing_friendly_body() {
    let Some(mut world) = world_of(MAP) else {
        return;
    };
    let scale = world.scale();
    let node = world
        .entities()
        .iter()
        .find(|entity| matches!(entity.kind, EntityKind::Resource(_)))
        .map(|entity| entity.id)
        .expect("a bush at (12,6)");
    let villager = world.role_unit("villager").expect("villager");
    let at = |tx: i64| {
        (
            Fixed::from_raw(tx * scale + scale / 2),
            Fixed::from_raw(6 * scale + scale / 2),
        )
    };
    // Walker west, stander squarely on the line to the bush.
    let (wx, wy) = at(7);
    let walker = EntityId(9_501);
    world
        .submit_checked(Command::Spawn {
            id: walker,
            player: 1,
            kind: EntityKind::Unit,
            unit: Some(villager),
            position: (wx, wy),
            speed: Fixed::parse("0.8", scale).expect("a speed"),
            hp: 25,
            amount: 0,
        })
        .expect("walker spawns");
    let (sx, sy) = at(9);
    let stander = EntityId(9_502);
    world.step().expect("the spawns land");

    world
        .submit_checked(Command::Gather {
            villager: walker,
            node,
        })
        .expect("a gather order");
    world.step().expect("the order lands");
    // Stander placed AFTER the route exists, squarely on its straight line:
    // plan-time avoidance cannot explain going round; only the step can.
    world
        .submit_checked(Command::Spawn {
            id: stander,
            player: 1,
            kind: EntityKind::Unit,
            unit: Some(villager),
            position: (sx, sy),
            speed: Fixed::parse("0.8", scale).expect("a speed"),
            hp: 25,
            amount: 0,
        })
        .expect("stander spawns");
    world.step().expect("the stander lands");

    let reach = world.reach_between(walker, stander).raw();
    let mut deepest: Option<(i64, i64, i64)> = None;
    let mut max_depth = i64::MIN;
    for tick in 0..1_500 {
        world.step().expect("step");
        let (a, b) = (
            world.position(walker).expect("alive"),
            world.position(stander).expect("alive"),
        );
        let (dx, dy) = (a.0.raw() - b.0.raw(), a.1.raw() - b.1.raw());
        // Strict box: touching the grown face is the certified graze, not a stack.
        if dx.abs() < reach && dy.abs() < reach {
            let depth = (reach - dx.abs()).min(reach - dy.abs());
            if depth > max_depth {
                max_depth = depth;
                deepest = Some((tick, dx, dy));
            }
        }
    }
    assert!(
        deepest.is_none(),
        "STACK the gatherer went strictly inside the stander's box (reach {reach}): {:?}",
        deepest
    );
}
