//! **Ground that goes stale is re-planned on the tick it is discovered** (P4, `docs/archive/research/parity-plan.md`).
//!
//! The original's epilogue re-plans on **every** terrain collision (`0x122f`, `0x128b`: *"We have %d non-past collisions and %d terrain
//! collisions, repathing"*), and so does ours (D332): no throttle stands between a newly appeared wall and the search that gets round it.
//! The one count that remains is the off-grid fallback in `an_unreachable_off_grid_aim_is_given_up_on_the_third_refusal` below: an aim no
//! step can reach is given up after three consecutive refusals (owner ruling 2026-12-23).
//!
//! Written before the change (D7, SPEC §11).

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

fn map_text() -> String {
    let mut text = String::from("schema = 1\n[map]\nwidth = 40\nheight = 24\nterrain = [\n");
    for _ in 0..24 {
        text.push_str("  \"");
        text.push_str(&"G".repeat(40));
        text.push_str("\",\n");
    }
    text.push_str("]\n[[map.town_center]]\nplayer = 1\nx = 1\ny = 1\n[[map.town_center]]\nplayer = 2\nx = 38\ny = 22\n");
    text
}

fn world_of(text: &str) -> World {
    let resources = common::present(
        &repo("config/resources.toml"),
        ruage_data::load_resources_file,
    );
    let settings: Settings = common::present(&repo("config/sim.toml"), ruage_data::load_sim_file);
    let map: Map = common::must(
        "load_map_str",
        ruage_data::load_map_str(text, "immediate_replan.toml", &resources),
    );
    let economy: Economy =
        common::present(&repo("config/economy.toml"), ruage_data::load_economy_file);
    let units: Units = common::must(
        "load_units_file",
        ruage_data::load_units_file(&repo("config/gamedata/units.toml")),
    );
    let mut world = common::must("World::new", World::new(&settings, 7));
    common::must("seed_from", world.seed_from(&map, &economy, &units));
    common::must("load_resources", world.load_resources(&resources));
    world
}

fn a_villager(world: &mut World, id: u32, tile: (i64, i64)) -> EntityId {
    let villager = world.role_unit("villager").expect("a villager role");
    let scale = world.scale();
    world
        .submit_checked(Command::Spawn {
            id: EntityId(id),
            player: 1,
            kind: EntityKind::Unit,
            unit: Some(villager),
            position: (
                Fixed::from_raw(tile.0 * scale + scale / 2),
                Fixed::from_raw(tile.1 * scale + scale / 2),
            ),
            speed: Fixed::parse("0.8", scale).expect("a speed"),
            hp: 25,
            amount: 0,
        })
        .expect("a villager");
    world.step().expect("the villager lands");
    EntityId(id)
}

/// **A wall that appears in a walker's lane costs him one tick, not twenty.** He is ordered ten tiles east on open ground, the route is one
/// straight leg, and two ticks into the walk a palisade segment lands squarely in the lane. The original re-plans on that very collision; the
/// claim here is that the route is rebuilt and bends round the wall within **three** ticks of it appearing.
#[test]
fn a_wall_in_the_lane_is_replanned_the_tick_it_is_seen() {
    let scale = 20_000i64;
    let mut world = world_of(&map_text());
    let walker = a_villager(&mut world, 1_001, (10, 12));
    let goal = (
        Fixed::from_raw(20 * scale + scale / 2),
        Fixed::from_raw(12 * scale + scale / 2),
    );
    world
        .submit_checked(Command::WalkTo {
            unit: walker,
            to: goal,
            target: None,
        })
        .expect("a walk is ordered");
    world.step().expect("the walk starts");
    assert_eq!(
        world.route_points(walker).len(),
        1,
        "open ground must answer with one leg, or this fixture is not testing a stale route"
    );

    // Two ticks in, put a wall across the lane.
    for tick in 0..2 {
        world.step().expect("a tick");
        assert!(tick < 2);
    }
    let palisade = world.role_unit("palisade_wall").expect("a palisade role");
    world
        .submit_checked(Command::Spawn {
            id: EntityId(9_001),
            player: 1,
            kind: EntityKind::Building,
            unit: Some(palisade),
            position: (Fixed::from_raw(11 * scale), Fixed::from_raw(12 * scale)),
            speed: Fixed::ZERO,
            hp: 9_900,
            amount: 0,
        })
        .expect("a wall segment lands");
    // **Walk until he is refused, one tick at a time**, and ask what the plan did on the tick of the refusal.
    let mut stopped = None;
    let mut previous = world.entity(walker).expect("the walker").position;
    for tick in 0..40 {
        let before = world.repaths();
        world.step().expect("a tick");
        let now = world.entity(walker).expect("the walker").position;
        if now == previous {
            stopped = Some((tick, before, world.repaths()));
            break;
        }
        previous = now;
    }
    let Some((tick, before, after)) = stopped else {
        panic!("the wall never stopped him: the fixture measures nothing");
    };
    assert!(
        after > before,
        "on tick {tick} ground refused him and the route was not re-planned ({before} -> {after} re-paths): a stale route is a man \
         standing still while the search he needs waits out a timer"
    );
}

/// **An off-grid aim that no step can reach is given up on the third refusal** (owner ruling
/// 2026-12-23: *"3 tries would do"* - the unreachable aim is approached, then skipped fast).
///
/// The geometry is measured, not assumed. A tree stands at the off-grid point (262000, 250000)
/// in tile (13, 12); on open ground the gather route ends at the tree's grown face (256000,
/// 250000). A palisade column on tile x = 12 then appears across the lane, so the route's
/// closest answer is the column's grown face at x = 236000 (tile edge 240000 less the man's
/// 4000 reach) - also off-grid. The gather walk re-aims at the node whenever its waypoint sits
/// underfoot, so standing on that face he pushes east into it every tick: consecutive ground
/// refusals, the exact shape the old woodcutter freeze took. After three of them the re-plan
/// must aim at the face point's tile centre (230000, 250000) instead, six 1000-raw steps west:
/// centre at +8 ticks from his first stand. Speed 1.0 (step 1000 a tick) is what lands him
/// exactly on the face mid-leg on the way in - at the harness villager's 0.8 the 26000-raw
/// walk stops half a step short and the fixture measures a different scene. Measured on the
/// pre-change code: centre at +26 (the fallback fired on the twenty-first refusal tick, then
/// six steps west), which the bound below refuses.
#[test]
fn an_unreachable_off_grid_aim_is_given_up_on_the_third_refusal() {
    let scale = 20_000i64;
    let mut world = world_of(&map_text());
    let wood = world.slot_of("wood").expect("a wood column");
    world
        .submit_checked(Command::Spawn {
            id: EntityId(9_100),
            player: 0,
            kind: EntityKind::Resource(wood),
            unit: None,
            position: (Fixed::from_raw(262_000), Fixed::from_raw(250_000)),
            speed: Fixed::ZERO,
            hp: 20,
            amount: 100,
        })
        .expect("a tree");
    world.step().expect("the tree lands");
    let villager = world.role_unit("villager").expect("a villager role");
    world
        .submit_checked(Command::Spawn {
            id: EntityId(1_002),
            player: 1,
            kind: EntityKind::Unit,
            unit: Some(villager),
            position: (Fixed::from_raw(210_000), Fixed::from_raw(250_000)),
            speed: Fixed::parse("1.0", scale).expect("a speed"),
            hp: 25,
            amount: 0,
        })
        .expect("a villager");
    world.step().expect("the villager lands");
    let walker = EntityId(1_002);
    world
        .submit_checked(Command::Gather {
            villager: walker,
            node: EntityId(9_100),
        })
        .expect("a gather order");
    world.step().expect("the walk starts");
    assert_eq!(
        world.route_points(walker),
        vec![(Fixed::from_raw(256_000), Fixed::from_raw(250_000))],
        "open ground must route him to the tree's grown face, or this fixture is not testing an off-grid aim"
    );
    world.step().expect("a tick");
    // The wall appears after the order, across the whole height, so there is no way round it.
    let palisade = world.role_unit("palisade_wall").expect("a palisade role");
    for y in 0..24i64 {
        world
            .submit_checked(Command::Spawn {
                id: EntityId(9_002 + u32::try_from(y).expect("a wall index")),
                player: 1,
                kind: EntityKind::Building,
                unit: Some(palisade),
                position: (Fixed::from_raw(12 * scale), Fixed::from_raw(y * scale)),
                speed: Fixed::ZERO,
                hp: 9_900,
                amount: 0,
            })
            .expect("a wall segment lands");
    }
    world.step().expect("the wall lands");

    let face = (Fixed::from_raw(236_000), Fixed::from_raw(250_000));
    let centre = (Fixed::from_raw(230_000), Fixed::from_raw(250_000));
    let mut previous = world.entity(walker).expect("the walker").position;
    let mut first_stand: Option<u64> = None;
    let mut stand_pos: Option<(Fixed, Fixed)> = None;
    let mut reached: Option<u64> = None;
    for tick in 1..=120u64 {
        world.step().expect("a tick");
        let now = world.entity(walker).expect("the walker").position;
        if first_stand.is_none() && now == previous {
            first_stand = Some(tick);
            stand_pos = Some(now);
        }
        previous = now;
        if first_stand.is_some() && now == centre {
            reached = Some(tick);
            break;
        }
    }
    let Some(first_stand) = first_stand else {
        panic!("he never stood at the wall: the fixture measures nothing");
    };
    assert_eq!(
        stand_pos,
        Some(face),
        "he must come to rest on the column's grown face (236000, 250000) - measured geometry, or the counts below measure a different scene"
    );
    let Some(reached) = reached else {
        panic!(
            "he never reached the aim tile's centre (230000, 250000) within 120 ticks of his first stand on tick {first_stand} at {face:?}"
        );
    };
    let waited = reached - first_stand;
    assert_eq!(
        waited, 8,
        "he reached the aim tile's centre {waited} ticks after his first stand (stand tick {first_stand}, centre tick {reached}): three refusals at the face, then six 1000-raw steps west to the centre"
    );
}
