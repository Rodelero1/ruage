//! **Gatherers take a place each - and press only when no place is free.**
//!
//! This file was written for the opposite rule. Until 2026-11-22 the owner's ruling was *"Drop it and let the crowds jam"* (D289)
//! with the seat book cut (D293), on the reading that the binary computes a depenetration and discards it (D290) - so a second
//! man on a node was *required* to press into the first, and this fixture failed any pair that stood a body's width apart.
//!
//! He saw the result and ruled again (D356's ruling 1, 2026-11-22): *"the second man steps to the next free spot near the same
//! tree/mine (the game's own placement rule), and only goes idle if there is none"*. That is `func_002699A0` - a **side** is
//! picked and the candidate is placed `ext_a + ext_b + 0.01` out from it, refusing any obstructed candidate - and it is the
//! **arrival** rule, not a press floor during a walk: D290 stands, because the depenetration a moving body computes is still
//! discarded. The assertion below is inverted with the ruling, and it says so.
//!
//! Written before the change (D7, SPEC §11); the rule it now pins was watched failing at **0 raw** apart
//! (`docs/reviews/2026-11-22-d357-the-arrival-is-a-placement.md`).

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

/// One tree at (10,10) with room on every side; nothing else to eat or chop.
const MAP: &str = r#"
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
  "GGGGGGGGGGFGGGGGGGGGGG",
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
[[map.resource]]
kind = "wood"
amount = 50000
hp = 0
tiles = [[10,10]]
[[map.town_center]]
player = 1
x = 1
y = 1
[[map.town_center]]
player = 2
x = 20
y = 20
"#;

fn world_of(map_text: &str) -> Option<World> {
    if !repo("config/gamedata/units.toml").exists() {
        return None;
    }
    let resources = common::present(
        &repo("config/resources.toml"),
        ruage_data::load_resources_file,
    );
    let settings: Settings = common::present(&repo("config/sim.toml"), ruage_data::load_sim_file);
    let map: Map = common::must(
        "load_map_str",
        ruage_data::load_map_str(map_text, "press.toml", &resources),
    );
    let economy: Economy =
        common::present(&repo("config/economy.toml"), ruage_data::load_economy_file);
    let units: Units = common::must(
        "load_units_file",
        ruage_data::load_units_file(&units_file()),
    );
    let mut world = common::must("World::new", World::new(&settings, 7));
    common::must("seed_from", world.seed_from(&map, &economy, &units));
    common::must("load_resources", world.load_resources(&resources));
    Some(world)
}

fn units_file() -> PathBuf {
    repo("config/gamedata/units.toml")
}

/// **A pack for boxes without the generated data** (D8): the four units the
/// assignment below needs, with the reference pack's own numbers (VMBAS 83:
/// 25 hp, 0.8 tiles/s, 0.2 radius; VMLUM 123: 0.39 work rate, carry 10;
/// RTWC 109: 4x4; scout 448). Lets this file's new pin run on any box.
const INLINE_UNITS: &str = r#"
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

/// The same opening position as `world_of`, but the units come from
/// `INLINE_UNITS`, so the pin below runs where the generated pack is absent.
fn world_with_inline_units() -> World {
    world_with_inline_units_on(MAP)
}

/// `world_with_inline_units` on an explicit map text, for fixtures whose
/// geometry differs (a crowd needs a bigger room than a pair).
fn world_with_inline_units_on(map_text: &str) -> World {
    let resources = common::present(
        &repo("config/resources.toml"),
        ruage_data::load_resources_file,
    );
    let settings: Settings = common::present(&repo("config/sim.toml"), ruage_data::load_sim_file);
    let map: Map = common::must(
        "load_map_str",
        ruage_data::load_map_str(map_text, "press.toml", &resources),
    );
    let economy: Economy =
        common::present(&repo("config/economy.toml"), ruage_data::load_economy_file);
    let units: Units = common::must(
        "load_units_str",
        ruage_data::load_units_str(INLINE_UNITS, "inline-units.toml"),
    );
    let mut world = common::must("World::new", World::new(&settings, 7));
    common::must("seed_from", world.seed_from(&map, &economy, &units));
    common::must("load_resources", world.load_resources(&resources));
    world
}

fn spawn(world: &mut World, at: (i64, i64), id: u32) -> EntityId {
    let scale = world.scale();
    let villager = world.role_unit("villager").expect("villager");
    let id = EntityId(id);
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
            speed: Fixed::parse("0.8", scale).expect("a speed"),
            hp: 25,
            amount: 0,
        })
        .expect("a villager");
    world.step().expect("the villager lands");
    id
}

/// **Two men on one tree stand pressed, both taking from it.**
#[test]
fn two_gatherers_on_one_tree_press_in() {
    let Some(mut world) = world_of(MAP) else {
        return;
    };
    let tree = world
        .entities()
        .iter()
        .find(|entity| matches!(entity.kind, EntityKind::Resource(_)))
        .map(|entity| entity.id)
        .expect("the tree");
    // Both on the same side, two tiles apart, so their seats - if there are seats - are next to each other rather than opposite.
    let a = spawn(&mut world, (12, 10), 9_700);
    let b = spawn(&mut world, (12, 12), 9_701);
    for man in [a, b] {
        world
            .submit_checked(Command::Gather {
                villager: man,
                node: tree,
            })
            .expect("a gather order");
    }

    // Long enough for both to arrive, take, bank and come back.
    let scale = world.scale();
    let mut closest = i64::MAX;
    let mut both_taking = false;
    for _ in 0..2_000 {
        world.step().expect("stepping");
        let taking = |id: EntityId| {
            world.entity(id).is_some_and(
                |e| matches!(e.task, Task::Gather { progress, .. } if progress.raw() > 0),
            )
        };
        if taking(a) && taking(b) {
            both_taking = true;
            let (pa, pb) = (
                world.position(a).expect("alive"),
                world.position(b).expect("alive"),
            );
            let (dx, dy) = (pa.0.raw() - pb.0.raw(), pa.1.raw() - pb.1.raw());
            closest = closest.min((dx * dx + dy * dy).isqrt());
        }
    }
    assert!(
        both_taking,
        "the two never took from the tree on the same tick, so the fixture measures nothing"
    );
    // A villager's radius is 0.2, so two of them touch at 0.4 of a tile (`2 * radius`). **A place each** means at least that:
    // the rule was the opposite until D356's ruling 1, and the assertion is inverted with it rather than softened.
    let diameter = scale * 2 / 5;
    assert!(
        closest >= diameter,
        "the two stood {:.3} tiles apart at their closest while both working - an arriving man is placed a body's width \
         along the node's side (D356, `func_002699A0`)",
        closest as f64 / scale as f64
    );
}

/// **A node crew is placed apart on assignment** - the arrival half of the
/// `func_002699A0` / `func_002697C0` rule (Task 4's pin; the spawn half is
/// covered by `spawn_apart`): two men ordered onto one tree both take from
/// it, and while both take they stand at least **`ext_a + ext_b + 0.01`**
/// apart - the pair's own radii plus a hundredth of a tile - on distinct
/// points beside the node, never stacked on one.
///
/// Written before the change it pins (D7, SPEC §11): the tree already
/// separates arrivals (`arrival_seat`), so the red run below disables the
/// seat to show the stacking the pin guards against, then restores it.
///
/// Runs without the generated pack (`world_with_inline_units`), so it
/// executes on any box; the assertion quotes the world's own radii, not a
/// hardcoded number.
#[test]
fn crew_separates_on_assignment() {
    let mut world = world_with_inline_units();
    let tree = world
        .entities()
        .iter()
        .find(|entity| matches!(entity.kind, EntityKind::Resource(_)))
        .map(|entity| entity.id)
        .expect("the tree");
    // Both on the same side, two tiles apart, like the press-in fixture above.
    let a = spawn(&mut world, (12, 10), 9_700);
    let b = spawn(&mut world, (12, 12), 9_701);
    for man in [a, b] {
        world
            .submit_checked(Command::Gather {
                villager: man,
                node: tree,
            })
            .expect("a gather order");
    }

    // Long enough for both to arrive, take, bank and come back.
    let scale = world.scale();
    let mut closest = i64::MAX;
    let mut both_taking = false;
    for _ in 0..2_000 {
        world.step().expect("stepping");
        let taking = |id: EntityId| {
            world.entity(id).is_some_and(
                |e| matches!(e.task, Task::Gather { progress, .. } if progress.raw() > 0),
            )
        };
        if taking(a) && taking(b) {
            both_taking = true;
            let (pa, pb) = (
                world.position(a).expect("alive"),
                world.position(b).expect("alive"),
            );
            let (dx, dy) = (pa.0.raw() - pb.0.raw(), pa.1.raw() - pb.1.raw());
            closest = closest.min((dx * dx + dy * dy).isqrt());
        }
    }
    assert!(
        both_taking,
        "the two never took from the tree on the same tick, so the fixture measures nothing"
    );
    // **The pair's own measure**: `ext_a + ext_b + 0.01`, the game's step-out
    // (`func_002699A0`), read off the world's radii so a pack change moves it.
    let need = world.body_radius_of(a) + world.body_radius_of(b) + world.scale() / 100;
    assert!(
        closest >= need,
        "the two stood {:.3} tiles apart at their closest while both working, against the {:.3} their bodies need \
         - an arriving man is stepped out by the pair's radii plus a hundredth (D356, `func_002699A0`)",
        closest as f64 / scale as f64,
        need as f64 / scale as f64
    );
}

/// One tree at (12,12) on a bigger map, with room for a crowd to race it.
const RACE_MAP: &str = r#"
schema = 1
[map]
width = 26
height = 26
terrain = [
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGFGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGGGGGG",
]
[[map.resource]]
kind = "wood"
amount = 500000
hp = 0
tiles = [[12,12]]
[[map.town_center]]
player = 1
x = 1
y = 1
[[map.town_center]]
player = 2
x = 24
y = 24
"#;

/// **A crowd race separates every arrival** - the discriminating pin for the
/// arrival rule (`func_002699A0`, D356's ruling 1).
///
/// Twelve men ring one tree at distance three and are ordered onto it on the
/// same tick. The walk alone does NOT separate this fixture: with the seat
/// call disabled the race piles up (watched: 5,934 overlapped taking-pair
/// ticks, deepest 7,491 raw against the 8,000 two bodies need). With the seat
/// live, no two men taking from the tree ever overlap - overlap here is the
/// seat's own trigger (`dx < own + his && dy < own + his`, the Chebyshev box
/// the seat checks), so a regression in the seat goes red where the pair
/// fixture stays green.
///
/// Runs without the generated pack (`world_with_inline_units_on`), so it
/// executes on any box.
#[test]
fn crew_separates_in_a_crowd_race() {
    let mut world = world_with_inline_units_on(RACE_MAP);
    let tree = world
        .entities()
        .iter()
        .find(|entity| matches!(entity.kind, EntityKind::Resource(_)))
        .map(|entity| entity.id)
        .expect("the tree");
    // Three men a side, all round the tree, so every face is raced at once.
    let ring = [
        (15, 12),
        (15, 13),
        (15, 11),
        (9, 12),
        (9, 13),
        (9, 11),
        (12, 15),
        (13, 15),
        (11, 15),
        (12, 9),
        (13, 9),
        (11, 9),
    ];
    let mut crew = Vec::new();
    for (n, at) in ring.iter().enumerate() {
        crew.push(spawn(&mut world, *at, 9_700 + n as u32));
    }
    for man in &crew {
        // The ring is full by design (D186): the men the node cannot seat go
        // idle, and the pin only constrains the men who take.
        let _ = world.submit_checked(Command::Gather {
            villager: *man,
            node: tree,
        });
    }
    // Long enough for the race to arrive, pile, seat, take and bank.
    let mut taking_pairs = 0u64;
    let mut overlap_ticks = 0u64;
    for _ in 0..6_000 {
        world.step().expect("stepping");
        let taking: Vec<EntityId> = crew
            .iter()
            .copied()
            .filter(|id| {
                world.entity(*id).is_some_and(
                    |e| matches!(e.task, Task::Gather { progress, .. } if progress.raw() > 0),
                )
            })
            .collect();
        for (i, a) in taking.iter().enumerate() {
            for b in &taking[i + 1..] {
                taking_pairs += 1;
                let (pa, pb) = (
                    world.position(*a).expect("alive"),
                    world.position(*b).expect("alive"),
                );
                let (dx, dy) = (
                    (pa.0.raw() - pb.0.raw()).abs(),
                    (pa.1.raw() - pb.1.raw()).abs(),
                );
                // **Overlapped, not merely touching**: the seat's own trigger,
                // the Chebyshev box both bodies' radii draw. Touching (a full
                // 8,000 raw apart side by side) is legal and expected in a
                // crowd; overlap is what the seat exists to remove.
                let touch = world.body_radius_of(*a) + world.body_radius_of(*b);
                if dx < touch && dy < touch {
                    overlap_ticks += 1;
                }
            }
        }
    }
    assert!(
        taking_pairs > 0,
        "nobody ever took from the tree in pairs, so the fixture measures nothing"
    );
    assert_eq!(
        overlap_ticks, 0,
        "two men taking from one tree overlapped on {overlap_ticks} taking-pair ticks - \
         an arrival whose spot is held must be stepped out by the pair's radii plus a hundredth (D356, `func_002699A0`)"
    );
}

/// **The gather action records DE's observed ignore bits (U35 RULED 2026-12-01).**
///
/// ActionGather sets bit 1 and clears bit 0 on its row around `call 0x141075e10` (Task 1 §4); bit meanings stay
/// UNREAD and are filed as inference, and the id-array (`same_tick_villagers_are_not_mates`, `group_overlap.rs`)
/// stays the behavior authority. This pins only that a gatherer at his node carries bit 1 set and bit 0 clear —
/// the mechanism's observable half.
#[test]
fn gather_marks_the_observed_ignore_bits() {
    let mut world = world_with_inline_units_on(RACE_MAP);
    let tree = world
        .entities()
        .iter()
        .find(|entity| matches!(entity.kind, EntityKind::Resource(_)))
        .map(|entity| entity.id)
        .expect("the tree");
    let ring = [
        (15, 12),
        (15, 13),
        (15, 11),
        (9, 12),
        (9, 13),
        (9, 11),
        (12, 15),
        (13, 15),
        (11, 15),
        (12, 9),
        (13, 9),
        (11, 9),
    ];
    let mut crew = Vec::new();
    for (n, at) in ring.iter().enumerate() {
        crew.push(spawn(&mut world, *at, 9_700 + n as u32));
    }
    for man in &crew {
        let _ = world.submit_checked(Command::Gather {
            villager: *man,
            node: tree,
        });
    }
    let mut taking = Vec::new();
    for _ in 0..6_000 {
        world.step().expect("stepping");
    }
    for man in &crew {
        if world
            .entity(*man)
            .is_some_and(|e| matches!(e.task, Task::Gather { progress, .. } if progress.raw() > 0))
        {
            taking.push(*man);
        }
    }
    assert!(
        !taking.is_empty(),
        "nobody is taking at the end of the race, so the fixture measures nothing"
    );
    // Bit 1 is what ActionGather sets (`edx = 1 @0x140b93887`), bit 0 what it clears (`@0x140b938a8`).
    for man in &taking {
        assert!(
            world.ignore_bit(*man, 1),
            "a gatherer taking at his node does not carry bit 1: the observed set is missing"
        );
        assert!(
            !world.ignore_bit(*man, 0),
            "a gatherer taking at his node carries bit 0: the observed clear is missing"
        );
    }
}

/// One tree at (10,10) with a second tree directly east at (11,10): the east
/// face of the target's grown box lies on blocked ground (every node blocks
/// its tile while it holds anything).
const TWO_TREES_MAP: &str = r#"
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
  "GGGGGGGGGGFFGGGGGGGGGG",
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
[[map.resource]]
kind = "wood"
amount = 50000
hp = 0
tiles = [[10,10]]
[[map.resource]]
kind = "wood"
amount = 50000
hp = 0
tiles = [[11,10]]
[[map.town_center]]
player = 1
x = 1
y = 1
[[map.town_center]]
player = 2
x = 20
y = 20
"#;

/// **An arrival is never seated on blocked ground (U31 RULED 2026-12-02: follow DE).**
///
/// DE's `func_002699A0` refuses any candidate its obstruction query marks, fifty
/// tries; the tree's seat refused bodies only (`body_holds`), so a seat beside a
/// second tree landed inside the blocked tile. Two adjacent trees force it: the
/// target's east face lies on the blocker's tile, the friend takes east of the
/// target, and the mover crowding him is seated east — on blocked ground.
#[test]
fn arrival_seat_refuses_blocked_ground() {
    let mut world = world_with_inline_units_on(TWO_TREES_MAP);
    let scale = world.scale();
    let tree = world
        .entities()
        .iter()
        .filter(|entity| matches!(entity.kind, EntityKind::Resource(_)))
        .min_by_key(|entity| {
            let p = entity.position;
            (p.0.raw() - (10 * scale + scale / 2)).abs()
                + (p.1.raw() - (11 * scale + scale / 2)).abs()
        })
        .map(|entity| entity.id)
        .expect("the west tree");
    // A crowd, not a pair: the pair separates without ever overlapping, so no
    // seat fires and the pin passes vacuously. Twelve men down four lanes
    // provably crowd (the race pin piles 5,934 overlapped ticks with the seat
    // disabled), and the east lane seats onto the blocker's tile.
    let ring = [
        (15, 12),
        (15, 13),
        (15, 11),
        (9, 12),
        (9, 13),
        (9, 11),
        (12, 15),
        (13, 15),
        (11, 15),
        (12, 9),
        (13, 9),
        (11, 9),
    ];
    let mut crew = Vec::new();
    for (n, at) in ring.iter().enumerate() {
        crew.push(spawn(&mut world, *at, 9_700 + n as u32));
    }
    for man in &crew {
        let _ = world.submit_checked(Command::Gather {
            villager: *man,
            node: tree,
        });
    }
    let taking = |world: &World, id: EntityId| {
        world
            .entity(id)
            .is_some_and(|e| matches!(e.task, Task::Gather { progress, .. } if progress.raw() > 0))
    };
    let mut taking_men = Vec::new();
    for _ in 0..6_000 {
        world.step().expect("stepping");
    }
    for man in &crew {
        if taking(&world, *man) {
            taking_men.push(*man);
        }
    }
    assert!(
        !taking_men.is_empty(),
        "nobody is taking at the end of the race, so the fixture measures nothing"
    );
    // Every seated man stands on walkable ground — never inside the blocker's
    // tile. (No clearance fit test: face seats stand within body radius of the
    // node's own blocked tile by design, clearance −200; bodies overlap tiles,
    // the node face holds them. The refusal is the tile's blocked state.)
    for man in &taking_men {
        let p = world.position(*man).expect("alive");
        let (tx, ty) = (p.0.raw().div_euclid(scale), p.1.raw().div_euclid(scale));
        let (Ok(tx), Ok(ty)) = (u16::try_from(tx), u16::try_from(ty)) else {
            panic!("a taking man stands off the map at {tx},{ty}");
        };
        assert!(
            world.tile_walkable(tx, ty),
            "the arrival seat put a gatherer on blocked tile ({tx},{ty}): the seat refuses bodies but not ground"
        );
    }
}

/// **The gather-action contact surface grows the node by 95% of the mover's radius (U34 RULED 2026-12-01).**
///
/// DE scales the gather-action margin ×0.95 (`0x140b7b441`, `+0x78` × `[0x14369ff60]`); the walk and MovingObject
/// sites stay 1.0 (the graze pin `growth_has_no_095_shrink` proves the walk half). `+0x78` is UNREAD — ported as the
/// mover's radius, filed as inference. The pair fixture below provably seats one arrival (the spacing pin above goes
/// red with the seat disabled); the seated man sits on a grown face, so his Chebyshev depth is exactly
/// `node_half + own*95/100` — under exact growth it would be `node_half + own`.
#[test]
fn gather_seat_uses_the_095_margin() {
    let mut world = world_with_inline_units_on(RACE_MAP);
    let tree = world
        .entities()
        .iter()
        .find(|entity| matches!(entity.kind, EntityKind::Resource(_)))
        .map(|entity| entity.id)
        .expect("the tree");
    // Three men a side, all round the tree: simultaneous arrival crowds every face, so the seat provably fires —
    // with the seat live no taking pair ever overlaps; with it disabled the same race piles 5,934 overlapped
    // taking-pair ticks (the race pin below).
    let ring = [
        (15, 12),
        (15, 13),
        (15, 11),
        (9, 12),
        (9, 13),
        (9, 11),
        (12, 15),
        (13, 15),
        (11, 15),
        (12, 9),
        (13, 9),
        (11, 9),
    ];
    let mut crew = Vec::new();
    for (n, at) in ring.iter().enumerate() {
        crew.push(spawn(&mut world, *at, 9_700 + n as u32));
    }
    for man in &crew {
        let _ = world.submit_checked(Command::Gather {
            villager: *man,
            node: tree,
        });
    }
    // The seated arrival sits on a grown face: one axis stands exactly the grown depth out from the node centre.
    // Collect every taking man's Chebyshev depth across the settled race; the seated ones share one exact value.
    let scale = world.scale();
    let node_half = scale / 2;
    let face_095 = node_half + world.body_radius_of(crew[0]) * 95 / 100;
    let mut depths = std::collections::BTreeSet::new();
    let mut taking_ticks = 0u64;
    for _ in 0..6_000 {
        world.step().expect("stepping");
        let tree_pos = world.position(tree).expect("the tree stands");
        for man in &crew {
            let taking = world.entity(*man).is_some_and(
                |e| matches!(e.task, Task::Gather { progress, .. } if progress.raw() > 0),
            );
            if !taking {
                continue;
            }
            taking_ticks += 1;
            let p = world.position(*man).expect("alive");
            depths.insert(
                (p.0.raw() - tree_pos.0.raw())
                    .abs()
                    .max((p.1.raw() - tree_pos.1.raw()).abs()),
            );
        }
    }
    assert!(
        taking_ticks > 0,
        "nobody ever took from the tree, so the fixture measures nothing"
    );
    assert!(
        depths.contains(&face_095),
        "no taking man ever stood on the 0.95-grown face ({face_095} raw): depths seen {depths:?} — the gather margin is exact"
    );
}
