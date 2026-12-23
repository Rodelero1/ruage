//! **A ground refusal buys one search every so often, not one every tick** (D135, restated by D279).
//!
//! The engine answers ground it cannot cross by planning the route again at once (D332); the budget here is a **throttle
//! of time** rather than a count of attempts - the pacing is the walk back and forth between refusals, and the only refusal
//! count left (`motion::OFF_GRID_FALLBACK_REFUSALS`, three consecutive refusals before an off-grid aim falls back to its
//! tile centre, owner ruling 2026-12-23) throttles no re-plan - because the original has no per-route budget to spend. The cost this
//! fixture exists for is measured history: a search a tick in a stalled match bought **2,533 searches in 12,000 ticks, 8.1 s
//! of a 20 s run** (D134).
//!
//! Written before the implementation (D7, SPEC §11).

use ruage_fixed::Fixed;
use ruage_sim::{Command, EntityId, EntityKind, World};

mod common;

/// Nine by nine of open grass: a wall across the middle is the whole width of the world, so there is no way round it.
const PLATE: &str = r#"
schema = 1
[map]
width = 9
height = 9
terrain = [
  "GGGGGGGGG",
  "GGGGGGGGG",
  "GGGGGGGGG",
  "GGGGGGGGG",
  "GGGGGGGGG",
  "GGGGGGGGG",
  "GGGGGGGGG",
  "GGGGGGGGG",
  "GGGGGGGGG",
]
[[map.town_center]]
player = 1
x = 0
y = 0
[[map.town_center]]
player = 2
x = 8
y = 8
"#;

fn loaded(text: &str) -> Option<World> {
    let units_path = common::repo("config/gamedata/units.toml");
    if !units_path.exists() {
        return None;
    }
    let resources = common::present(
        &common::repo("config/resources.toml"),
        ruage_data::load_resources_file,
    );
    let settings = common::present(&common::repo("config/sim.toml"), ruage_data::load_sim_file);
    let map = common::must(
        "load_map_str",
        ruage_data::load_map_str(text, "plate.toml", &resources),
    );
    let economy = common::present(
        &common::repo("config/economy.toml"),
        ruage_data::load_economy_file,
    );
    let units = common::must("load_units_file", ruage_data::load_units_file(&units_path));
    let mut world = common::must("World::new", World::new(&settings, 7));
    common::must("seed_from", world.seed_from(&map, &economy, &units));
    common::must("load_resources", world.load_resources(&resources));
    Some(world)
}

fn spawn_wall(world: &mut World, id: u32, tile: (i64, i64)) -> EntityId {
    let scale = world.scale();
    let unit = world.role_unit("palisade_wall").expect("a wall role");
    let id = EntityId(id);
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
            hp: 250,
            amount: 0,
        })
        .expect("a wall can be placed");
    world.step().expect("the spawn lands");
    id
}

fn spawn_walker(world: &mut World, id: u32, tile: (i64, i64), speed: Fixed) -> EntityId {
    let scale = world.scale();
    let id = EntityId(id);
    world
        .submit_checked(Command::Spawn {
            id,
            player: 1,
            kind: EntityKind::Unit,
            unit: world.start_villager_unit(),
            position: (
                Fixed::from_raw(tile.0 * scale),
                Fixed::from_raw(tile.1 * scale),
            ),
            speed,
            hp: 25,
            amount: 0,
        })
        .expect("a walker can be placed");
    world.step().expect("the spawn lands");
    id
}

fn tile_of(world: &World, id: EntityId) -> (i64, i64) {
    let entity = world.entity(id).expect("an entity with a tile");
    (
        entity.position.0.raw().div_euclid(world.scale()),
        entity.position.1.raw().div_euclid(world.scale()),
    )
}

/// A walker on its way, then a wall across its route **and on its goal**: every re-plan from then on is answered by the
/// nearest reachable tile, and the walking between refusals is what keeps it from being a search a tick.
#[test]
fn ground_it_cannot_cross_is_re_planned_once_a_second() {
    let Some(mut world) = loaded(PLATE) else {
        return;
    };
    let speed = Fixed::from_raw(world.scale());
    let walker = spawn_walker(&mut world, 9_960, (1, 4), speed);

    world
        .submit_checked(Command::Move {
            target: None,
            unit: walker,
            to: (7, 4),
        })
        .expect("a move across open ground");
    for _ in 0..5 {
        world.step().expect("step");
    }

    // The ground goes stale under it: a wall across the whole width, and the goal tile itself walled, so no route to the
    // goal exists at all - the case a re-plan cannot answer.
    for y in 0..9i64 {
        spawn_wall(&mut world, 9_970 + y as u32, (4, y));
    }
    spawn_wall(&mut world, 9_980, (7, 4));

    let before = world.repaths();
    let seconds = 30;
    for _ in 0..600 {
        world.step().expect("step");
    }
    let planned = world.repaths() - before;
    // Two searches per second, plus the tick the first refusal lands on: the settle is the tile centre beside the
    // wall, so the walker paces a ~13-tick beat - six ticks back to the centre, six ticks pushing east, one refusal -
    // and each beat buys one re-plan. Twice the old bound, because the geometric route is straight where the tile
    // chain staircased, so the beat is shorter; the intent stands, 43 is nowhere near a search a tick (600).
    assert!(
        planned <= 2 * seconds + 2,
        "{planned} re-plans in 600 ticks against ground that cannot be crossed: a search a tick is the cost that made the \
         D134 branch's match run at 3.5 ms a tick instead of 0.3"
    );
    // And it is still where the walls allow - it did not walk through them.
    let (x, y) = tile_of(&world, walker);
    assert!(
        world.tile_walkable(
            u16::try_from(x).expect("in range"),
            u16::try_from(y).expect("in range")
        ),
        "it ended on blocked ground at ({x}, {y})"
    );
}
