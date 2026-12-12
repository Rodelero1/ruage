//! ADR 0029 fence-or-yard banking: carriers bank at the outer fence or in the yard.
//!
//! Written before the change (D7, SPEC §11). Four pins:
//! (a) a walk kisses the town-centre core (split solid boxes, yard crossed);
//! (b) a load banks at the outer fence;
//! (c) a load never banks past the body's own radius (no step slack);
//! (d) a Return route aims at the nearest wall point, not the anchor.
//!
//! The 0027 companion (kiss binds every job, not only Move) lands in the same
//! two-line gate removal the Return pins below pin down: the Return walk is the
//! non-Move arrival the gate used to refuse the pillow.

use ruage_fixed::Fixed;
use ruage_sim::{Command, EntityId, EntityKind, Task, World};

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

fn pace_of(world: &World) -> Fixed {
    let villager_role = world.role_unit("villager").expect("a villager role");
    world
        .entities()
        .iter()
        .find(|entity| {
            entity.player == 1
                && entity
                    .unit
                    .is_some_and(|u| world.is_family(u, villager_role))
        })
        .map(|entity| entity.speed)
        .expect("a villager with a speed")
}

fn spawn_unit(world: &mut World, player: u8, tile: (i64, i64), speed: Fixed) -> EntityId {
    let scale = world.scale();
    let id = next_id(world);
    let unit = world.role_unit("villager").expect("a villager role");
    world
        .submit_checked(Command::Spawn {
            id,
            player,
            kind: EntityKind::Unit,
            unit: Some(unit),
            position: (
                Fixed::from_raw(tile.0 * scale),
                Fixed::from_raw(tile.1 * scale),
            ),
            speed,
            hp: 100,
            amount: 0,
        })
        .expect("a unit spawns");
    world.step().expect("the spawn lands");
    id
}

fn spawn_building(world: &mut World, player: u8, role: &str, tile: (i64, i64)) -> EntityId {
    let scale = world.scale();
    let id = next_id(world);
    let unit = world.role_unit(role).expect("a building role");
    world
        .submit_checked(Command::Spawn {
            id,
            player,
            kind: EntityKind::Building,
            unit: Some(unit),
            position: (
                Fixed::from_raw(tile.0 * scale),
                Fixed::from_raw(tile.1 * scale),
            ),
            speed: Fixed::ZERO,
            hp: 1200,
            amount: 0,
        })
        .expect("a building spawns");
    world.step().expect("the spawn lands");
    id
}

fn raw_pos(world: &World, id: EntityId) -> (i64, i64) {
    let at = world.position(id).expect("a position");
    (at.0.raw(), at.1.raw())
}

fn settle(world: &mut World, ticks: u32) {
    for _ in 0..ticks {
        world.step().expect("step");
    }
}

/// The town centre on the map: player 1's finished building.
fn town_centre(world: &World) -> EntityId {
    world
        .entities()
        .iter()
        .find(|entity| {
            entity.player == 1
                && entity.kind == EntityKind::Building
                && entity.construction.is_none()
        })
        .map(|entity| entity.id)
        .expect("player 1's town centre")
}

/// A clean outer corner of the town centre's solid core: the blocked tiles are
/// the core, the yard around them is walkable, and the diagonal outside the
/// corner is free ground with room to spawn three tiles out.
fn core_corner_approach(world: &World, tc: EntityId) -> ((i64, i64), (Fixed, Fixed), (i64, i64)) {
    let scale = world.scale();
    let entity = world.entity(tc).expect("the town centre stands");
    let apos = (entity.position.0.raw(), entity.position.1.raw());
    let anchor = (apos.0.div_euclid(scale), apos.1.div_euclid(scale));
    let (wide, tall) = world
        .footprint_of(entity.unit.expect("a town centre unit"))
        .expect("a town centre footprint");
    let mut blocked = Vec::new();
    for dy in 0..tall {
        for dx in 0..wide {
            let (tx, ty) = (anchor.0 + i64::from(dx), anchor.1 + i64::from(dy));
            let walkable = u16::try_from(tx)
                .ok()
                .zip(u16::try_from(ty).ok())
                .is_some_and(|(x, y)| world.tile_walkable(x, y));
            if !walkable {
                blocked.push((tx, ty));
            }
        }
    }
    assert!(!blocked.is_empty(), "the core blocks some tile");
    let (cx, cy) = (
        blocked.iter().map(|(x, _)| *x).sum::<i64>() as f64 / blocked.len() as f64,
        blocked.iter().map(|(_, y)| *y).sum::<i64>() as f64 / blocked.len() as f64,
    );
    let free = |tx: i64, ty: i64| {
        u16::try_from(tx)
            .ok()
            .zip(u16::try_from(ty).ok())
            .is_some_and(|(x, y)| world.is_free_ground(x, y))
    };
    let mut corners: Vec<(i64, i64)> = Vec::new();
    for (tx, ty) in &blocked {
        let (bx, by) = (tx * scale, ty * scale);
        corners.push((bx, by));
        corners.push((bx + scale, by));
        corners.push((bx, by + scale));
        corners.push((bx + scale, by + scale));
    }
    for (kx, ky) in corners {
        let (sx, sy) = (
            if (kx as f64) < cx * scale as f64 {
                -1
            } else {
                1
            },
            if (ky as f64) < cy * scale as f64 {
                -1
            } else {
                1
            },
        );
        let tile = (kx.div_euclid(scale), ky.div_euclid(scale));
        let exterior = [(sx, 0), (0, sy), (sx, sy)]
            .iter()
            .all(|(dx, dy)| free(tile.0 + dx, tile.1 + dy));
        let spawn = (tile.0 + 3 * sx, tile.1 + 3 * sy);
        if exterior && free(spawn.0, spawn.1) {
            return (
                spawn,
                (
                    Fixed::from_raw(kx + sx * 1_000),
                    Fixed::from_raw(ky + sy * 1_000),
                ),
                (kx, ky),
            );
        }
    }
    panic!("no clean town-centre core corner on this map");
}

/// (a) A targeted walk at the town centre kisses the solid core, crossing the
/// walkable yard to do it: the centre rests its own radius off the core corner.
#[test]
fn walk_kisses_the_town_centre_core() {
    let Some(mut world) = fresh() else { return };
    let tc = town_centre(&world);
    let (spawn, click, corner) = core_corner_approach(&world, tc);
    let pace = pace_of(&world);
    let walker = spawn_unit(&mut world, 1, spawn, pace);
    let own = world.body_radius_of(walker);
    world
        .submit_checked(Command::WalkTo {
            unit: walker,
            to: (click.0, click.1),
            target: Some(tc),
        })
        .expect("a targeted walk at the town centre");
    settle(&mut world, 2_000);
    assert!(
        matches!(world.entity(walker).map(|e| e.task), Some(Task::Idle)),
        "the walk never arrived: {:?}",
        world.entity(walker).map(|e| e.task),
    );
    let (x, y) = raw_pos(&world, walker);
    let dist = ((x - corner.0) * (x - corner.0) + (y - corner.1) * (y - corner.1)).isqrt();
    assert!(
        dist >= own - 4 && dist <= own + 4,
        "CORE the walker stopped {dist} raw off the core corner against his own {own}: not a disc kiss",
    );
}

/// One villager, one bush beside one mill: the shared Return flow the fence,
/// yard and slack pins below all read.
fn return_setup() -> Option<(World, EntityId, EntityId, usize, u32)> {
    let mut world = fresh()?;
    let food = world.slot_of("food").expect("a food column");
    let mill = spawn_building(&mut world, 1, "mill", (20, 14));
    let scale = world.scale();
    let bush = next_id(&world);
    world
        .submit_checked(Command::Spawn {
            id: bush,
            player: 0,
            kind: EntityKind::Resource(food),
            unit: None,
            position: (Fixed::from_raw(20 * scale), Fixed::from_raw(13 * scale)),
            speed: Fixed::ZERO,
            hp: 0,
            amount: 400,
        })
        .expect("a bush");
    world.step().expect("one tick");
    let pace = pace_of(&world);
    // East of the bush, so the walk home runs diagonally at the mill: the ray
    // at the anchor and the nearest wall point do not coincide.
    let villager = spawn_unit(&mut world, 1, (21, 13), pace);
    world
        .submit_checked(Command::Gather {
            villager,
            node: bush,
        })
        .expect("the bush can be worked");
    let before = world.stock(1, food);
    Some((world, villager, mill, food, before))
}

/// (b) A load banks at the outer fence: the carrier walking home deposits.
#[test]
fn load_banks_at_the_outer_fence() {
    let Some((mut world, villager, _mill, food, before)) = return_setup() else {
        return;
    };
    for _ in 0..1_200 {
        world.step().expect("stepping");
    }
    let gained = world.stock(1, food) - before;
    assert!(
        gained > 0,
        "the carrier walking home banks the load: gained {gained}, task {:?}",
        world.entity(villager).map(|e| e.task),
    );
}

/// (c) A load never banks past the body's own radius: no step of slack.
/// Every deposit tick must see the carrier within his own radius of the fence
/// (plus two raw of kiss quantisation), never a step beyond it.
#[test]
fn far_bank_without_slack_is_refused() {
    let Some((mut world, villager, mill, food, before)) = return_setup() else {
        return;
    };
    let own = world.body_radius_of(villager);
    let mut banked = false;
    for _ in 0..1_200 {
        let gap = world
            .footprint_gap(world.position(villager).expect("a position"), mill)
            .expect("a mill gap");
        let stock = world.stock(1, food);
        world.step().expect("stepping");
        if world.stock(1, food) > stock {
            banked = true;
            assert!(
                gap <= own + 2,
                "SLACK the carrier banked {gap} raw off the fence against his own {own}: past the body",
            );
        }
    }
    assert!(banked, "the load never banked at all (before {before})");
}

/// (d) The Return aims at the nearest wall point, not the anchor: the route
/// handed over on the switch home ends at the wall, within a step of it.
#[test]
fn return_aims_at_the_nearest_wall_point() {
    let Some((mut world, villager, mill, _food, _before)) = return_setup() else {
        return;
    };
    let own = world.body_radius_of(villager);
    let anchor = raw_pos(&world, mill);
    for _ in 0..1_200 {
        world.step().expect("stepping");
        if matches!(
            world.entity(villager).map(|e| e.task),
            Some(Task::Return { .. })
        ) {
            break;
        }
    }
    assert!(
        matches!(
            world.entity(villager).map(|e| e.task),
            Some(Task::Return { .. })
        ),
        "the villager never turned for home",
    );
    let route = world.route_points(villager);
    let last = route.last().copied().expect("a route home");
    let here = world.position(villager).expect("a position");
    let wall = world.wall_point(here, mill, own).expect("a wall point");
    let rough = ((last.0.raw() - anchor.0).abs()).max((last.1.raw() - anchor.1).abs());
    let near = ((last.0.raw() - wall.0.raw()).abs()).max((last.1.raw() - wall.1.raw()).abs());
    // The plan aims at the wall, not the anchor: the solver answers a wall-edge goal with its Closest
    // point and the step walks the rest below, so the pin is the aim, not the exact endpoint. Aimed at
    // the anchor the route ends nearer the anchor than the wall (measured pre-change: 4,000 to the
    // anchor against 18,459 to the wall); aimed at the wall it ends nearer the wall.
    assert!(
        near < rough,
        "WALL the route home ends {near} raw from the wall point but {rough} from the anchor: it aims at the anchor, not the wall",
    );
}
