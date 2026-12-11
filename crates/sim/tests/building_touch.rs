//! Unified touch B: a Move at a building kisses its pillow — face or rounded corner.
//!
//! The goal projects onto the footprint grown by the mover's own radius with
//! quarter-circle corners (face slab → face offset, corner region → arc), and
//! the arrival cut lands the same pillow, so a targeted click and a ground
//! click on the building behave the same: a true disc-tangent kiss, never a
//! step short on a face and never a box-corner cut. Every tick still obeys
//! the speed gate (ADR 0027 amendment 2026-12-11).
//!
//! Written before the change (D7, SPEC §11).

use std::path::PathBuf;

use ruage_fixed::Fixed;
use ruage_sim::{Command, EntityId, EntityKind, Task, World};

mod common;

fn repo(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

fn seeded() -> Option<World> {
    if !repo("config/gamedata/units.toml").exists() {
        return None;
    }
    let resources = common::present(
        &repo("config/resources.toml"),
        ruage_data::load_resources_file,
    );
    let settings = common::present(&repo("config/sim.toml"), ruage_data::load_sim_file);
    let map = common::present(&repo("config/map.toml"), |path| {
        ruage_data::load_map_file(path, &resources)
    });
    let economy = common::present(&repo("config/economy.toml"), ruage_data::load_economy_file);
    let units = common::must(
        "load_units_file",
        ruage_data::load_units_file(&repo("config/gamedata/units.toml")),
    );
    let mut world = common::must("World::new", World::new(&settings, 7));
    common::must("seed_from", world.seed_from(&map, &economy, &units));
    common::must("load_resources", world.load_resources(&resources));
    Some(world)
}

/// An empty rectangle of the project map, clear on its west side, away from the seeded base.
fn open_patch(world: &World, width: i64, height: i64) -> Option<(i64, i64)> {
    for y in 26..56i64 {
        for x in 4..46i64 {
            let free = |tx: i64, ty: i64| {
                u16::try_from(tx)
                    .ok()
                    .zip(u16::try_from(ty).ok())
                    .is_some_and(|(tx, ty)| world.is_free_ground(tx, ty))
            };
            let clear = (0..height).all(|dy| (0..width).all(|dx| free(x + dx, y + dy)));
            let approach = (1..=3).all(|back| {
                world.is_free_ground(
                    u16::try_from(x - back).unwrap_or(0),
                    u16::try_from(y).unwrap_or(0),
                )
            });
            if clear && approach {
                return Some((x, y));
            }
        }
    }
    None
}

fn fresh_id(world: &World) -> u32 {
    world
        .entities()
        .iter()
        .map(|entity| entity.id.0)
        .max()
        .unwrap_or(0)
        + 1
}

fn spawn_unit(world: &mut World, role: &str, tile: (i64, i64), speed: &str) -> EntityId {
    let scale = world.scale();
    let id = EntityId(fresh_id(world));
    let unit = world.role_unit(role).expect(role);
    world
        .submit_checked(Command::Spawn {
            id,
            player: 1,
            kind: EntityKind::Unit,
            unit: Some(unit),
            position: (
                Fixed::from_raw(tile.0 * scale),
                Fixed::from_raw(tile.1 * scale),
            ),
            speed: Fixed::parse(speed, scale).expect("a walkable speed"),
            hp: 100,
            amount: 0,
        })
        .expect("a unit spawns");
    world.step().expect("the spawn lands");
    id
}

fn spawn_house(world: &mut World, tile: (i64, i64)) -> EntityId {
    let scale = world.scale();
    let id = EntityId(fresh_id(world));
    let unit = world.role_unit("house").expect("a house role");
    world
        .submit_checked(Command::Spawn {
            id,
            player: 1,
            kind: EntityKind::Building,
            unit: Some(unit),
            position: (
                Fixed::from_raw(tile.0 * scale),
                Fixed::from_raw(tile.1 * scale),
            ),
            speed: Fixed::ZERO,
            hp: 550,
            amount: 0,
        })
        .expect("a house spawns");
    world.step().expect("the spawn lands");
    id
}

/// The footprint's four corners in raw units, from the pack's own dims.
fn corners(world: &World, house: EntityId) -> Vec<(i64, i64)> {
    let entity = world.entity(house).expect("the house stands");
    let (ax, ay) = (entity.position.0.raw(), entity.position.1.raw());
    let (wide, tall) = world
        .footprint_of(entity.unit.expect("a house unit"))
        .expect("a house footprint");
    let scale = world.scale();
    let (w, h) = (i64::from(wide) * scale, i64::from(tall) * scale);
    vec![(ax, ay), (ax + w, ay), (ax, ay + h), (ax + w, ay + h)]
}

fn raw_pos(world: &World, id: EntityId) -> (i64, i64) {
    let at = world.position(id).expect("a position");
    (at.0.raw(), at.1.raw())
}

/// A corner approach whose exterior is verified free ground: the diagonal tile and both
/// side tiles, plus a free spawn three tiles out on the diagonal. A tree leaning on the corner
/// would legitimately block the last step - the walk strands where the ground refuses, not where
/// the pillow is - so the pin needs a clean corner. Panics when the map offers none.
fn corner_approach(world: &World, house: EntityId) -> ((i64, i64), (Fixed, Fixed)) {
    let scale = world.scale();
    let mut xs: Vec<i64> = corners(world, house).iter().map(|(x, _)| *x).collect();
    let mut ys: Vec<i64> = corners(world, house).iter().map(|(_, y)| *y).collect();
    xs.sort_unstable();
    ys.sort_unstable();
    for (cx, cy) in corners(world, house) {
        let (sx, sy) = (
            if cx == xs[0] { -1 } else { 1 },
            if cy == ys[0] { -1 } else { 1 },
        );
        let tile = (cx.div_euclid(scale), cy.div_euclid(scale));
        let free = |tx: i64, ty: i64| {
            u16::try_from(tx)
                .ok()
                .zip(u16::try_from(ty).ok())
                .is_some_and(|(x, y)| world.is_free_ground(x, y))
        };
        let exterior = [(sx, 0), (0, sy), (sx, sy)]
            .iter()
            .all(|(dx, dy)| free(tile.0 + dx, tile.1 + dy));
        let spawn = (tile.0 + 3 * sx, tile.1 + 3 * sy);
        if exterior && free(spawn.0, spawn.1) {
            return (
                spawn,
                (
                    Fixed::from_raw(cx + sx * 1_000),
                    Fixed::from_raw(cy + sy * 1_000),
                ),
            );
        }
    }
    panic!("no clean house corner on this map");
}

/// Euclidean distance from the unit's centre to the nearest footprint corner.
fn corner_dist(world: &World, unit: EntityId, house: EntityId) -> i64 {
    let (x, y) = raw_pos(world, unit);
    corners(world, house)
        .iter()
        .map(|(cx, cy)| ((x - cx) * (x - cx) + (y - cy) * (y - cy)).isqrt())
        .min()
        .unwrap_or(i64::MAX)
}

fn settle(world: &mut World, ticks: u32) {
    for _ in 0..ticks {
        world.step().expect("step");
    }
}

fn assert_idle(world: &World, unit: EntityId, what: &str) {
    assert!(
        matches!(world.entity(unit).map(|e| e.task), Some(Task::Idle)),
        "{what}: the walk never arrived: {:?}",
        world.entity(unit).map(|e| e.task),
    );
}

/// A targeted click on a house's face kisses the face: the centre rests exactly
/// its own radius off the wall, not a step short of it.
#[test]
fn villager_kisses_face_on_a_targeted_click() {
    let Some(mut world) = seeded() else { return };
    let Some(at) = open_patch(&world, 9, 6) else {
        return;
    };
    let scale = world.scale();
    let house = spawn_house(&mut world, at);
    let anchor = raw_pos(&world, house);
    let face_row = at.1 + 1;
    let walker = spawn_unit(&mut world, "villager", (at.0 - 4, face_row), "0.8");
    let own = world.body_radius_of(walker);
    world
        .submit_checked(Command::WalkTo {
            unit: walker,
            to: (
                Fixed::from_raw(anchor.0 + scale),
                Fixed::from_raw(anchor.1 + scale / 2),
            ),
            target: Some(house),
        })
        .expect("a targeted walk");
    settle(&mut world, 1_200);
    assert_idle(&world, walker, "targeted face");
    let gap = world
        .footprint_gap(raw_pos_fixed(&world, walker), house)
        .expect("a house gap");
    assert!(
        gap >= own && gap <= own + 2,
        "FACE the villager stopped {gap} raw off the wall against his own {own}: a step short, not a kiss",
    );
}

/// A targeted click at a house's corner kisses the rounded corner: the centre
/// rests its own radius off the corner point, not a box-corner cut away.
/// The click falls just outside the footprint, in the corner's own square -
/// the arc's direction - so the projection and the arrival both read corner.
#[test]
fn scout_kisses_corner_on_a_targeted_click() {
    let Some(mut world) = seeded() else { return };
    let Some(at) = open_patch(&world, 9, 6) else {
        return;
    };
    let house = spawn_house(&mut world, at);
    let (spawn, click) = corner_approach(&world, house);
    let scout = spawn_unit(&mut world, "scout_cavalry", spawn, "1.2");
    let own = world.body_radius_of(scout);
    world
        .submit_checked(Command::WalkTo {
            unit: scout,
            to: (click.0, click.1),
            target: Some(house),
        })
        .expect("a targeted corner walk");
    settle(&mut world, 1_200);
    assert_idle(&world, scout, "targeted corner");
    let dist = corner_dist(&world, scout, house);
    assert!(
        dist >= own - 4 && dist <= own + 4,
        "CORNER the scout stopped {dist} raw off the corner against his own {own}: a box cut ({} raw) or a shortfall, not a disc kiss",
        (1_414_213_562_373_095i64 * own / 1_000_000_000_000_000),
    );
}

/// A ground click on the same corner point kisses the same rounded corner:
/// both click kinds behave the same.
#[test]
fn villager_kisses_corner_on_a_ground_click() {
    let Some(mut world) = seeded() else { return };
    let Some(at) = open_patch(&world, 9, 6) else {
        return;
    };
    let house = spawn_house(&mut world, at);
    let (spawn, click) = corner_approach(&world, house);
    let walker = spawn_unit(&mut world, "villager", spawn, "0.8");
    let own = world.body_radius_of(walker);
    world
        .submit_checked(Command::WalkTo {
            unit: walker,
            to: (click.0, click.1),
            target: None,
        })
        .expect("a ground walk at the house corner");
    settle(&mut world, 1_200);
    assert_idle(&world, walker, "ground corner");
    let dist = corner_dist(&world, walker, house);
    assert!(
        dist >= own - 4 && dist <= own + 4,
        "GROUND CORNER the villager stopped {dist} raw off the corner against his own {own}: not the targeted click's kiss",
    );
}

/// A ground click inside the footprint kisses the face, like the targeted one.
#[test]
fn scout_kisses_face_on_a_ground_click() {
    let Some(mut world) = seeded() else { return };
    let Some(at) = open_patch(&world, 9, 6) else {
        return;
    };
    let scale = world.scale();
    let house = spawn_house(&mut world, at);
    let anchor = raw_pos(&world, house);
    let scout = spawn_unit(&mut world, "scout_cavalry", (at.0 + 4, at.1 + 1), "1.2");
    let own = world.body_radius_of(scout);
    world
        .submit_checked(Command::WalkTo {
            unit: scout,
            to: (
                Fixed::from_raw(anchor.0 + scale + scale / 2),
                Fixed::from_raw(anchor.1 + scale / 2),
            ),
            target: None,
        })
        .expect("a ground walk at the house face");
    settle(&mut world, 1_200);
    assert_idle(&world, scout, "ground face");
    let gap = world
        .footprint_gap(raw_pos_fixed(&world, scout), house)
        .expect("a house gap");
    assert!(
        gap >= own && gap <= own + 2,
        "GROUND FACE the scout stopped {gap} raw off the wall against his own {own}: not the targeted click's kiss",
    );
}

/// No tick of any of the four kiss walks moves further than the speed gate
/// allows (ADR 0027 amendment 2026-12-11: per-tick dist <= speed/tick_rate,
/// all tasks, no position-write placements).
#[test]
fn kiss_walks_never_exceed_the_speed_cap() {
    let Some(mut world) = seeded() else { return };
    let Some(at) = open_patch(&world, 9, 6) else {
        return;
    };
    let scale = world.scale();
    let house = spawn_house(&mut world, at);
    let anchor = raw_pos(&world, house);
    let face_row = at.1 + 1;
    let (corner_spawn, corner_click) = corner_approach(&world, house);
    let orders: Vec<(EntityId, Command)> = vec![
        (
            spawn_unit(&mut world, "villager", (at.0 - 4, face_row), "0.8"),
            Command::WalkTo {
                unit: EntityId(0),
                to: (
                    Fixed::from_raw(anchor.0 + scale),
                    Fixed::from_raw(anchor.1 + scale / 2),
                ),
                target: Some(house),
            },
        ),
        (
            spawn_unit(&mut world, "scout_cavalry", corner_spawn, "1.2"),
            Command::WalkTo {
                unit: EntityId(0),
                to: (corner_click.0, corner_click.1),
                target: Some(house),
            },
        ),
    ];
    let mut walkers = Vec::new();
    for (unit, order) in orders {
        let order = match order {
            Command::WalkTo { to, target, .. } => Command::WalkTo { unit, to, target },
            other => other,
        };
        world.submit_checked(order).expect("a kiss walk");
        walkers.push(unit);
    }
    // Two ground clicks join the same watch.
    let ground_corner = spawn_unit(&mut world, "villager", corner_spawn, "0.8");
    world
        .submit_checked(Command::WalkTo {
            unit: ground_corner,
            to: (corner_click.0, corner_click.1),
            target: None,
        })
        .expect("a ground corner walk");
    walkers.push(ground_corner);
    let ground_face = spawn_unit(&mut world, "scout_cavalry", (at.0 + 4, at.1 + 1), "1.2");
    world
        .submit_checked(Command::WalkTo {
            unit: ground_face,
            to: (
                Fixed::from_raw(anchor.0 + scale + scale / 2),
                Fixed::from_raw(anchor.1 + scale / 2),
            ),
            target: None,
        })
        .expect("a ground face walk");
    walkers.push(ground_face);

    let tick_rate = i64::from(world.tick_rate_hz().max(1));
    let mut violations: Vec<(u32, u32, i64, i64)> = Vec::new();
    for tick in 0..1_200u32 {
        let before: std::collections::BTreeMap<u32, (i64, i64, i64)> = walkers
            .iter()
            .filter_map(|id| {
                world.entity(*id).map(|e| {
                    (
                        id.0,
                        (e.position.0.raw(), e.position.1.raw(), e.speed.raw()),
                    )
                })
            })
            .collect();
        world.step().expect("step");
        for id in &walkers {
            let Some(entity) = world.entity(*id) else {
                continue;
            };
            let Some((qx, qy, speed_raw)) = before.get(&id.0).copied() else {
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
                violations.push((tick, id.0, dist, cap));
            }
        }
        if violations.len() >= 8 {
            break;
        }
    }
    assert!(
        violations.is_empty(),
        "JUMP a kiss walk moved further than its speed allows: {:?}",
        &violations[..violations.len().min(8)],
    );
}

fn raw_pos_fixed(world: &World, id: EntityId) -> (Fixed, Fixed) {
    world.position(id).expect("a position")
}
