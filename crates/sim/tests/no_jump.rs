//! No single-tick jump over a standing body (U39), and the seed-7 berry ring holds tight.
//!
//! A jump is one tick's walked segment intersecting another live body's box: the walk-through the past rule
//! licensed (a spent route's fresh stamp called a stopped rester past, and the step was taken through him).
//! Refused after this slice: a refused move waits in place and retries. Arrival seats are walked walk-goals
//! on the continuous ring (ADR 0027 amendment 2026-12-11), never position writes, and are pinned exact by
//! the margin fixture and by the speed-cap pin in this file.
//!
//! Written before the change (D7, SPEC §11). Fixture 1 holds throughout (the pair was never strictly inside).
//! Fixture 2 watched failing in max-step form (a seated man covered 2,896 raw in the tick the seat lands
//! against an 800 step) under placement; placement removed, the speed-cap pin below guards the walk.

use std::path::PathBuf;

use ruage_fixed::Fixed;
use ruage_sim::{Command, EntityId, EntityKind, World};

mod common;

fn repo(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

/// A world on the named seed from the hand-built corridor map below.
fn corridor_world(seed: u64) -> Option<World> {
    if !repo("config/gamedata/units.toml").exists() {
        return None;
    }
    let resources = common::present(
        &repo("config/resources.toml"),
        ruage_data::load_resources_file,
    );
    let settings = common::present(&repo("config/sim.toml"), ruage_data::load_sim_file);
    let map = common::must(
        "load_map_str",
        ruage_data::load_map_str(CORRIDOR, "corridor.toml", &resources),
    );
    let economy = common::present(&repo("config/economy.toml"), ruage_data::load_economy_file);
    let units = common::must(
        "load_units_file",
        ruage_data::load_units_file(&repo("config/gamedata/units.toml")),
    );
    let mut world = common::must("World::new", World::new(&settings, seed));
    common::must("seed_from", world.seed_from(&map, &economy, &units));
    common::must("load_resources", world.load_resources(&resources));
    Some(world)
}

/// A one-tile corridor: two tree rows with a walkable lane between them.
const CORRIDOR: &str = r#"
schema = 1
[map]
width = 14
height = 9
terrain = [
  "GGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGG",
  "FFFFFFFFFFFFFF",
  "GGGGGGGGGGGGGG",
  "FFFFFFFFFFFFFF",
  "GGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGG",
]
[[map.resource]]
kind = "wood"
amount = 100
hp = 0
tiles = [[2,3],[3,3],[4,3],[5,3],[6,3],[7,3],[8,3],[9,3],[10,3],[11,3]]
[[map.resource]]
kind = "wood"
amount = 100
hp = 0
tiles = [[2,5],[3,5],[4,5],[5,5],[6,5],[7,5],[8,5],[9,5],[10,5],[11,5]]
[[map.town_center]]
player = 1
x = 2
y = 7
[[map.town_center]]
player = 2
x = 11
y = 7
"#;

fn spawn_knight(world: &mut World, id: EntityId, player: u8, x: u16, y: u16) {
    let unit = world.role_unit("knight").expect("a knight role");
    let scale = world.scale();
    world
        .submit_checked(Command::Spawn {
            id,
            player,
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

/// **A corridor swap never goes strictly inside.** Two knights (0.25 + 0.25 =
/// the full lane) meet head-on with a tick between the orders, so neither is
/// the other's mate. The pair must meet, and neither tick may end with one
/// body strictly inside the other's grown box (`dx < reach && dy < reach` on
/// both axes): touching the face is the game's contact, going inside is the
/// jump this slice bans. Seed 2400.
#[test]
fn a_corridor_swap_never_goes_strictly_inside() {
    let Some(mut world) = corridor_world(2400) else {
        return;
    };
    let a = EntityId(9_500);
    let b = EntityId(9_501);
    spawn_knight(&mut world, a, 1, 3, 4);
    spawn_knight(&mut world, b, 2, 10, 4);
    world.step().expect("the spawns land");

    world
        .submit_checked(Command::Move {
            target: None,
            unit: a,
            to: (10, 4),
        })
        .expect("a walks east");
    world.step().expect("a tick between the orders");
    world
        .submit_checked(Command::Move {
            target: None,
            unit: b,
            to: (3, 4),
        })
        .expect("b walks west");

    let reach = world.reach_between(a, b).raw();
    let scale = world.scale();
    let mut closest = i64::MAX;
    let mut deepest: Option<(u32, i64, i64)> = None;
    for tick in 0..2_000u32 {
        world.step().expect("step");
        let (pa, pb) = (
            world.position(a).expect("a walks"),
            world.position(b).expect("b walks"),
        );
        let (dx, dy) = (
            (pa.0.raw() - pb.0.raw()).abs(),
            (pa.1.raw() - pb.1.raw()).abs(),
        );
        closest = closest.min((dx * dx + dy * dy).isqrt());
        if dx < reach && dy < reach {
            deepest = Some((tick, dx, dy));
        }
    }
    assert!(
        closest <= reach + scale / 2,
        "the pair never met: closest {closest} raw against reach {reach}"
    );
    assert!(
        deepest.is_none(),
        "JUMP the corridor swap went strictly inside (reach {reach}): {deepest:?}"
    );
}

/// One bush at (18,14) with room on every side, on the project map's seed.
fn bush_world() -> Option<(World, EntityId)> {
    let mut world = common::fresh()?;
    let food = world.slot_of("food").expect("a food column");
    let bush = EntityId(
        world
            .entities()
            .iter()
            .map(|entity| entity.id.0)
            .max()
            .unwrap_or(0)
            + 1,
    );
    let scale = world.scale();
    world
        .submit_checked(Command::Spawn {
            id: bush,
            player: 0,
            kind: EntityKind::Resource(food),
            unit: None,
            position: (Fixed::from_raw(18 * scale), Fixed::from_raw(14 * scale)),
            speed: Fixed::ZERO,
            hp: 0,
            amount: 600,
        })
        .expect("a bush");
    world.step().expect("the bush lands");
    Some((world, bush))
}

/// **A gathering crew never lands inside a standing body** (U39, seed 7).
///
/// The walk-through this slice bans ends with a body inside another live body: the past rule walked the winner
/// through the paused loser a step at a time, and every one of those landings sat strictly inside the grown box.
/// This watch reads the end of every tick in the gather scene: a pair that was apart and is now strictly inside
/// (both axes under the pair's own reach - touching the face is contact, not entry) is the banned landing, no
/// matter which exemption let it through. A pair that starts inside is a walk-out, not a landing, and two mates
/// walking over each other are the formation walk-over.
///
/// Only bodies that stood still all tick count on the receiving side: route spent or removed, unmoved, unpaused
/// before and after. A body that moved, gained a route, or (un)paused mid-tick reads differently depending on who
/// steps when, so judging those would pin the tick order, not the rule.
///
/// Written before the change (D7, SPEC §11): watched failing in max-step form (a seated man covered 2,896 raw in
/// the tick the seat lands against an 800 step); the crossing form foundered on short placements and mid-tick
/// ordering, and this end-state form is what survives - it would have gone red on the old walk-through, which
/// settled arrivals strictly inside their holders.
#[test]
fn a_gathering_crew_never_lands_inside_a_standing_body() {
    let Some((mut world, bush)) = bush_world() else {
        return;
    };
    let villager_role = world.role_unit("villager").expect("a villager role");
    let scale = world.scale();
    let pace = Fixed::parse("0.8", scale).expect("a villager's speed");
    let _step = pace.raw() / world.tick_rate_hz().max(1) as i64;
    let spots = [(17, 14), (17, 15), (18, 15), (19, 14), (19, 15), (17, 13)];
    let mut crew = Vec::new();
    for (x, y) in spots {
        let id = EntityId(
            world
                .entities()
                .iter()
                .map(|entity| entity.id.0)
                .max()
                .unwrap_or(0)
                + 1,
        );
        world
            .submit_checked(Command::Spawn {
                id,
                player: 1,
                kind: EntityKind::Unit,
                unit: Some(villager_role),
                position: (
                    Fixed::from_raw(i64::from(x) * scale),
                    Fixed::from_raw(i64::from(y) * scale),
                ),
                speed: pace,
                hp: 25,
                amount: 0,
            })
            .expect("a villager");
        crew.push(id);
        world.step().expect("the spawn lands");
    }
    for id in &crew {
        world
            .submit_checked(Command::Gather {
                villager: *id,
                node: bush,
            })
            .expect("the bush can be worked");
    }

    // Snapshot every live body before the tick: position, route-holding, and pause. The movement pass
    // runs bodies in order, so only bodies that neither moved nor changed standing across the tick read the
    // same however the tick interleaves; the receiver below must have stood still on both sides.
    let mut before: std::collections::BTreeMap<u32, (i64, i64, bool, bool)> = world
        .entities()
        .iter()
        .filter(|e| e.kind == EntityKind::Unit && e.hp > 0)
        .map(|e| {
            (
                e.id.0,
                (
                    e.position.0.raw(),
                    e.position.1.raw(),
                    !world.route_points(e.id).is_empty(),
                    e.pause_remaining > 0,
                ),
            )
        })
        .collect();
    let mut landings: Vec<(u32, u32, u32)> = Vec::new();
    for tick in 0..2_400u32 {
        world.step().expect("step");
        let live: Vec<(u32, i64, i64, bool, bool)> = world
            .entities()
            .iter()
            .filter(|e| e.kind == EntityKind::Unit && e.hp > 0)
            .map(|e| {
                (
                    e.id.0,
                    e.position.0.raw(),
                    e.position.1.raw(),
                    !world.route_points(e.id).is_empty(),
                    e.pause_remaining > 0,
                )
            })
            .collect();
        for (a, ax, ay, a_route, a_paused) in &live {
            for (b, bx, by, b_route, b_paused) in &live {
                if a >= b {
                    continue;
                }
                let Some((qx, qy, a_had_route, a_was_paused)) = before.get(a).copied() else {
                    continue;
                };
                let Some((rx, ry, b_had_route, b_was_paused)) = before.get(b).copied() else {
                    continue;
                };
                let reach = world.reach_between(EntityId(*a), EntityId(*b)).raw();
                let apart_before = (qx - rx).abs() >= reach || (qy - ry).abs() >= reach;
                let inside_after = (ax - bx).abs() < reach && (ay - by).abs() < reach;
                if !apart_before || !inside_after {
                    continue;
                }
                // Mates walking over each other are the formation walk-over.
                if world.is_mate(EntityId(*a), EntityId(*b))
                    || world.is_mate(EntityId(*b), EntityId(*a))
                {
                    continue;
                }
                // The receiver must have stood still on both sides of the tick: no route before or after,
                // unmoved, unpaused.
                let a_moved = qx != *ax || qy != *ay;
                let b_moved = rx != *bx || ry != *by;
                let a_receives = !a_had_route && !a_route && !a_was_paused && !a_paused && !a_moved;
                let b_receives = !b_had_route && !b_route && !b_was_paused && !b_paused && !b_moved;
                if a_receives || b_receives {
                    landings.push((tick, *a, *b));
                }
            }
        }
        before = world
            .entities()
            .iter()
            .filter(|e| e.kind == EntityKind::Unit && e.hp > 0)
            .map(|e| {
                (
                    e.id.0,
                    (
                        e.position.0.raw(),
                        e.position.1.raw(),
                        !world.route_points(e.id).is_empty(),
                        e.pause_remaining > 0,
                    ),
                )
            })
            .collect();
    }
    assert!(
        landings.is_empty(),
        "STACK a crew man landed strictly inside a standing body: {:?}",
        &landings[..landings.len().min(8)],
    );
}

/// **No tick moves a body further than its speed allows** (ADR 0027 amendment 2026-12-11).
///
/// Every tick's displacement obeys the speed gate, all tasks: Euclidean distance between the
/// tick's start and end positions is at most `speed / tick_rate_hz`. A placement write is a
/// jump by this ruler no matter what it was destination-checked against, and the seat-7 probe
/// shows the license (2,896 raw in the seat tick against an 800 step). Written first (RED):
/// placement seats exceed the gate, walked ring seats must not.
#[test]
fn a_gathering_crew_never_exceeds_its_speed_cap() {
    let Some((mut world, bush)) = bush_world() else {
        return;
    };
    let villager_role = world.role_unit("villager").expect("a villager role");
    let scale = world.scale();
    let pace = Fixed::parse("0.8", scale).expect("a villager's speed");
    let spots = [(17, 14), (17, 15), (18, 15), (19, 14), (19, 15), (17, 13)];
    let mut crew = Vec::new();
    for (x, y) in spots {
        let id = EntityId(
            world
                .entities()
                .iter()
                .map(|entity| entity.id.0)
                .max()
                .unwrap_or(0)
                + 1,
        );
        world
            .submit_checked(Command::Spawn {
                id,
                player: 1,
                kind: EntityKind::Unit,
                unit: Some(villager_role),
                position: (
                    Fixed::from_raw(i64::from(x) * scale),
                    Fixed::from_raw(i64::from(y) * scale),
                ),
                speed: pace,
                hp: 25,
                amount: 0,
            })
            .expect("a villager");
        crew.push(id);
        world.step().expect("the spawn lands");
    }
    for id in &crew {
        world
            .submit_checked(Command::Gather {
                villager: *id,
                node: bush,
            })
            .expect("the bush can be worked");
    }

    let tick_rate = i64::from(world.tick_rate_hz().max(1));
    let mut violations: Vec<(u32, u32, i64, i64)> = Vec::new();
    for tick in 0..2_400u32 {
        let before: std::collections::BTreeMap<u32, (i64, i64, i64)> = world
            .entities()
            .iter()
            .filter(|e| e.kind == EntityKind::Unit && e.hp > 0)
            .map(|e| {
                (
                    e.id.0,
                    (e.position.0.raw(), e.position.1.raw(), e.speed.raw()),
                )
            })
            .collect();
        world.step().expect("step");
        for entity in world
            .entities()
            .iter()
            .filter(|e| e.kind == EntityKind::Unit && e.hp > 0)
        {
            let Some((qx, qy, speed_raw)) = before.get(&entity.id.0).copied() else {
                continue;
            };
            let (ax, ay) = (entity.position.0.raw(), entity.position.1.raw());
            let (dx, dy) = (ax - qx, ay - qy);
            if dx == 0 && dy == 0 {
                continue;
            }
            let cap = speed_raw / tick_rate;
            let dist =
                (i128::from(dx) * i128::from(dx) + i128::from(dy) * i128::from(dy)).isqrt() as i64;
            if dist > cap {
                violations.push((tick, entity.id.0, dist, cap));
            }
        }
        if violations.len() >= 8 {
            break;
        }
    }
    assert!(
        violations.is_empty(),
        "JUMP a tick moved further than speed allows: {:?}",
        &violations[..violations.len().min(8)],
    );
}
