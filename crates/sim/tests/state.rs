//! **P1a: a world can be written down and read back, and the two are the same world** (D235).
//!
//! The engine's half of P1: the tool-side converter behind the seam has nothing to convert *to* until the world's state can
//! be written and loaded, and the property that matters is not "the file parses" but **"the loaded world ticks the same"**.
//! Anything a write drops that the simulation reads shows up as a divergence inside a hundred ticks; anything derived and not
//! rebuilt on load (the bonus table, the sight cache) shows up immediately.
//!
//! Written before `World::state`/`World::from_state` exist (D7, SPEC §11).

use std::path::PathBuf;

use ruage_fixed::Fixed;
use ruage_sim::{Command, EntityId, EntityKind, Task, World};

fn repo(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

fn pack() -> Option<ruage_data::ContentPack> {
    let units = repo("config/gamedata/units.toml");
    if !units.exists() {
        eprintln!(
            "skipping: {} is not present (generated data, D8)",
            units.display()
        );
        return None;
    }
    Some(ruage_data::ContentPack::load(&repo("config")).expect("the pack"))
}

/// A match with work in it: two villagers told to gather wood, a house ordered, and three hundred ticks run, so the state
/// carries paths, tasks, timers and a random stream that has advanced.
fn a_match_in_progress(pack: &ruage_data::ContentPack) -> World {
    let mut economy = pack.economy.clone();
    economy.start.civs = vec!["British".to_owned()];
    economy.start.stock = [
        ("food".to_owned(), 4_000),
        ("wood".to_owned(), 4_000),
        ("gold".to_owned(), 2_000),
    ]
    .into_iter()
    .collect();
    let mut world = World::new(&pack.sim, 7).expect("world");
    world
        .seed_from(&pack.map, &economy, &pack.units)
        .expect("seeding");
    world
        .load_resources(&pack.resources)
        .expect("the pack fits the stockpile");
    world
        .load_research(&pack.techs, &pack.effects)
        .expect("research tables");
    let civs = ruage_data::load_civs_file(&repo("config/gamedata/civs.toml")).expect("civs.toml");
    world.load_civs(&civs).expect("the civ table");

    // A site and an order, so the state carries a path, a task and a construction the write has to keep.
    let villager = world
        .entities()
        .iter()
        .find(|entity| entity.player == 1 && entity.kind == EntityKind::Unit)
        .expect("a villager")
        .id;
    let house = world.role_unit("house").expect("a house role");
    let at = (0..40u16)
        .flat_map(|x| (0..40u16).map(move |y| (x, y)))
        .find(|(x, y)| world.site_fits(1, house, (*x, *y)))
        .expect("a free tile for a house");
    world
        .submit_checked(Command::Build {
            villager,
            unit: house,
            at,
        })
        .expect("a house order");
    for _ in 0..300 {
        world.step().expect("step");
    }
    world
}

/// **The round trip is the same world.** Same hash immediately - which catches a derived cache that load did not rebuild - and
/// the same hash after a hundred ticks, which catches a field the write dropped that the tick reads.
#[test]
fn a_world_written_and_read_back_ticks_the_same() {
    let Some(pack) = pack() else { return };
    let mut world = a_match_in_progress(&pack);

    let state = world.state(&pack).expect("the world writes itself down");
    let mut loaded = World::from_state(&pack, &state).expect("and reads itself back");
    assert_eq!(
        loaded.state_hash(),
        world.state_hash(),
        "the loaded world is not the world it was written from"
    );

    for tick in 0..100 {
        world.step().expect("step");
        loaded.step().expect("step");
        assert_eq!(
            loaded.state_hash(),
            world.state_hash(),
            "the two worlds part company at tick {tick} after the round trip"
        );
    }
    assert!(
        world.state_hash() != 0,
        "a world with work in it hashes to something"
    );
}

/// A farmer well into his spot cycle on a spawned farm at clear ground, so the written state
/// carries a non-default spot.
fn a_farmer_mid_cycle(pack: &ruage_data::ContentPack) -> (World, EntityId) {
    let mut economy = pack.economy.clone();
    economy.start.civs = vec!["British".to_owned()];
    let mut world = World::new(&pack.sim, 7).expect("world");
    world
        .seed_from(&pack.map, &economy, &pack.units)
        .expect("seeding");
    world
        .load_resources(&pack.resources)
        .expect("the pack fits");
    world
        .load_research(&pack.techs, &pack.effects)
        .expect("research tables");
    let civs = ruage_data::load_civs_file(&repo("config/gamedata/civs.toml")).expect("civs.toml");
    world.load_civs(&civs).expect("the civ table");
    let scale = world.scale();
    let (x, y) = (0..60u16)
        .flat_map(|y| (0..60u16).map(move |x| (x, y)))
        .find(|&(x, y)| (0..4).all(|dy| (0..4).all(|dx| world.is_free_ground(x + dx, y + dy))))
        .expect("clear ground for a farm");
    let farm = EntityId(9_100);
    world
        .submit_checked(Command::Spawn {
            id: farm,
            player: 1,
            kind: EntityKind::Building,
            unit: world.role_unit("farm"),
            position: (
                Fixed::from_raw(i64::from(x) * scale),
                Fixed::from_raw(i64::from(y) * scale),
            ),
            speed: Fixed::ZERO,
            hp: 480,
            amount: 175,
        })
        .expect("a farm");
    world.step().expect("the farm lands");
    let farmer = EntityId(9_101);
    world
        .submit_checked(Command::Spawn {
            id: farmer,
            player: 1,
            kind: EntityKind::Unit,
            unit: world.role_unit("villager"),
            position: (
                Fixed::from_raw(i64::from(x + 1) * scale + scale / 2),
                Fixed::from_raw(i64::from(y + 1) * scale + scale / 2),
            ),
            speed: Fixed::parse("0.8", scale).expect("a speed"),
            hp: 25,
            amount: 0,
        })
        .expect("a farmer");
    world.step().expect("the farmer lands");
    world
        .submit_checked(Command::Gather {
            villager: farmer,
            node: farm,
        })
        .expect("a gather order");
    // Step until visibly mid-cycle (the cycle's period is not the fixture's business).
    for _ in 0..4_000 {
        world.step().expect("stepping");
        let mid_cycle = matches!(
            world.entity(farmer).map(|entity| entity.task),
            Some(Task::Gather { spot, spot_food, .. }) if (spot, spot_food) != (0, 0)
        );
        if mid_cycle {
            break;
        }
    }
    (world, farmer)
}

/// **The farm spot is state, in the file and in the hash** (ADR 0035 invariant 4): a farmer
/// mid-cycle round-trips with his spot and at-spot food intact, and the two worlds tick the
/// same — a dropped spot would walk the loaded man to Stop 1 and part the hashes within
/// the hundred ticks.
#[test]
fn a_farmer_spot_round_trips_through_the_state() {
    let Some(pack) = pack() else { return };
    let (mut world, farmer) = a_farmer_mid_cycle(&pack);
    let spot_at_write = match world.entity(farmer).map(|entity| entity.task) {
        Some(Task::Gather {
            spot, spot_food, ..
        }) => (spot, spot_food),
        other => panic!("the farmer is not gathering his farm: {other:?}"),
    };
    assert_ne!(
        spot_at_write,
        (0, 0),
        "the fixture must write mid-cycle, not at the cycle's origin"
    );

    let state = world.state(&pack).expect("the world writes itself down");
    let mut loaded = World::from_state(&pack, &state).expect("and reads itself back");
    let spot_at_read = match loaded.entity(farmer).map(|entity| entity.task) {
        Some(Task::Gather {
            spot, spot_food, ..
        }) => (spot, spot_food),
        other => panic!("the loaded farmer is not gathering his farm: {other:?}"),
    };
    assert_eq!(
        spot_at_read, spot_at_write,
        "the spot did not survive the round trip"
    );
    assert_eq!(
        loaded.state_hash(),
        world.state_hash(),
        "the hashes part at the round trip"
    );
    for tick in 0..100 {
        world.step().expect("step");
        loaded.step().expect("step");
        assert_eq!(
            loaded.state_hash(),
            world.state_hash(),
            "the two worlds part company at tick {tick} after the round trip"
        );
    }
}

fn a_wood_gatherer(pack: &ruage_data::ContentPack) -> (World, EntityId) {
    let mut economy = pack.economy.clone();
    economy.start.civs = vec!["British".to_owned()];
    let mut world = World::new(&pack.sim, 7).expect("world");
    world
        .seed_from(&pack.map, &economy, &pack.units)
        .expect("seeding");
    world
        .load_resources(&pack.resources)
        .expect("the pack fits");
    world
        .load_research(&pack.techs, &pack.effects)
        .expect("research tables");
    let civs = ruage_data::load_civs_file(&repo("config/gamedata/civs.toml")).expect("civs.toml");
    world.load_civs(&civs).expect("the civ table");
    let villager = world
        .entities()
        .iter()
        .find(|entity| entity.player == 1 && entity.kind == EntityKind::Unit)
        .expect("a villager")
        .id;
    let wood = world.slot_of("wood").expect("a wood column");
    let here = world.position(villager).expect("a position");
    let tree = world
        .entities()
        .iter()
        .filter(|entity| entity.kind == EntityKind::Resource(wood))
        .min_by_key(|entity| {
            let dx = entity.position.0.raw() - here.0.raw();
            let dy = entity.position.1.raw() - here.1.raw();
            dx * dx + dy * dy
        })
        .expect("a tree")
        .id;
    world
        .submit_checked(Command::Gather {
            villager,
            node: tree,
        })
        .expect("a gather order");
    for _ in 0..5 {
        world.step().expect("stepping");
    }
    (world, villager)
}

/// **Inert farm fields contribute no hash bytes** (finding 3; `state.rs`'s conditional
/// convention — civ, observers, pause): this wood gatherer (spot 0, no at-spot food, no
/// stance) hashes exactly as the pre-spot-cycle layout did. The literal is that layout's
/// fingerprint for this fixed fixture; appending the farm fields unconditionally changes
/// it, which is the failure this pin exists to catch.
#[test]
fn a_nonfarm_gather_hashes_no_farm_bytes() {
    let Some(pack) = pack() else { return };
    let (world, villager) = a_wood_gatherer(&pack);
    match world.entity(villager).map(|entity| entity.task) {
        Some(Task::Gather {
            spot,
            spot_food,
            stance,
            ..
        }) => assert_eq!(
            (spot, spot_food, stance),
            (0, 0, (Fixed::ZERO, Fixed::ZERO)),
            "the fixture's gatherer must carry inert farm fields"
        ),
        other => panic!("not gathering: {other:?}"),
    }
    assert_eq!(
        world.state_hash(),
        0xbeb5_e5d3_c7b7_1988,
        "a zero-field gather hashed extra farm bytes (or the layout moved)"
    );
}

/// **A state that does not name a field is refused, not defaulted.** The whole point of writing the world as one structure is
/// that a missing field is an error; a loader that fills a gap with `Default` turns a corrupt file into a match that diverges
/// a hundred ticks later with nothing to point at. Truncation is the corruption a file actually suffers (a copy that stopped
/// short), and no part of a cut state may load.
#[test]
fn a_cut_state_is_refused() {
    let Some(pack) = pack() else { return };
    let world = a_match_in_progress(&pack);
    let state = world.state(&pack).expect("the world writes itself down");
    let cut = &state[..state.len() / 2];
    assert!(
        World::from_state(&pack, cut).is_err(),
        "half a state loaded as a world"
    );
}

/// **A state cannot be loaded against another pack.** The tables are the pack's, not the match's: a load against different
/// content would change what every unit does while the file still looks valid, so the identity is checked and named.
#[test]
fn a_state_from_another_pack_is_refused_by_name() {
    let Some(pack) = pack() else { return };
    let world = a_match_in_progress(&pack);
    let state = world.state(&pack).expect("the world writes itself down");

    let mut other = pack.clone();
    other.hash ^= 1;
    let refused = match World::from_state(&other, &state) {
        Err(error) => error,
        Ok(_) => panic!("a different pack was accepted"),
    };
    let text = refused.to_string();
    assert!(
        matches!(refused, ruage_sim::SimError::PackMismatch { .. }),
        "the refusal is not a pack mismatch: {text}"
    );
    assert!(
        text.contains(&pack.identity()) && text.contains(&other.identity()),
        "the refusal must name both packs: {text}"
    );
}
