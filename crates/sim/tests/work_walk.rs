//! Work walks are walks. A gatherer ordered past a stander goes round, never through.
//!
//! RED for ADR 0026 (single walk, formation only): D52's work-goal exemption lets
//! gather/build/return press through standing bodies. One walk refuses the deeper
//! press for every task; only moving formation mates are skipped.

use std::path::PathBuf;

use ruage_data::{Economy, Map, Sim as Settings, Units};
use ruage_fixed::Fixed;
use ruage_sim::{Command, EntityId, EntityKind, World};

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
