//! All-held arrival: wait or retarget, never take on a held place (0024 slice of U38-A).
//!
//! The order-time cap (D186: nine men a ring, the tenth answered with the
//! nearest free source or Idle) only counts men *working* the node. Idle
//! standers hold every arrival seat without counting against it, so an
//! admitted gatherer can arrive to find all fifty face candidates held.
//! Today that arrival takes on the held place, stacked inside a stander
//! (~1440 of 1500 ticks overlapped while taking, watched 2026-12-09). The
//! ruled shape (ADR 0024:14): retarget to the same-kind source in reach, else
//! wait — stand, keep the order, retry. Never take on a held place.
//!
//! Written before the change (SPEC §11, D7). Both pins fail on today's tree.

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

/// The four units the opening needs, with the reference pack's own numbers
/// (copied from `gather_press_in.rs`): villagers work, town centres seed.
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

// One tree at (10,10) on forest; the retarget map adds a second tree at
// (14,10) — four tiles off, inside gather reach (line of sight 4 + 5).
const LONE_MAP: &str = r#"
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

const PAIR_MAP: &str = r#"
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
  "GGGGGGGGGGFGGGFGGGGGGG",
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
tiles = [[14,10]]
[[map.town_center]]
player = 1
x = 1
y = 1
[[map.town_center]]
player = 2
x = 20
y = 20
"#;

fn world_on(map_text: &str, name: &str) -> World {
    let resources = common::present(
        &repo("config/resources.toml"),
        ruage_data::load_resources_file,
    );
    let settings: Settings = common::present(&repo("config/sim.toml"), ruage_data::load_sim_file);
    let map: Map = common::must(
        "load_map_str",
        ruage_data::load_map_str(map_text, name, &resources),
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

fn spawn(world: &mut World, at: (Fixed, Fixed), id: u32) -> EntityId {
    let scale = world.scale();
    let villager = world.role_unit("villager").expect("villager");
    let eid = EntityId(id);
    world
        .submit_checked(Command::Spawn {
            id: eid,
            player: 1,
            kind: EntityKind::Unit,
            unit: Some(villager),
            position: at,
            speed: Fixed::parse("0.8", scale).expect("a speed"),
            hp: 25,
            amount: 0,
        })
        .expect("a villager");
    world.step().expect("the villager lands");
    eid
}

/// Twelve idle standers on a tight ring (0.6 tiles) round the node. They hold
/// every one of the fifty face candidates without counting against the
/// order-time cap, which is what makes the arrival-time arm answer.
fn hold_every_seat(world: &mut World) -> Vec<EntityId> {
    hold_every_seat_at(world, 10, 10, 7_000)
}

/// The same ring centred on an explicit tile, with explicit ids.
fn hold_every_seat_at(world: &mut World, cx: i64, cy: i64, first_id: u32) -> Vec<EntityId> {
    let scale = world.scale();
    let mut holders = Vec::new();
    for i in 0..12u32 {
        let angle = f64::from(i) / 12.0 * std::f64::consts::TAU;
        let dx = (angle.cos() * 0.6 * scale as f64) as i64;
        let dy = (angle.sin() * 0.6 * scale as f64) as i64;
        holders.push(spawn(
            world,
            (
                Fixed::from_raw(cx * scale + scale / 2 + dx),
                Fixed::from_raw(cy * scale + scale / 2 + dy),
            ),
            first_id + i,
        ));
    }
    holders
}

fn node_at(world: &World, tx: i64) -> EntityId {
    world
        .entities()
        .iter()
        .filter(|entity| matches!(entity.kind, EntityKind::Resource(_)))
        .min_by_key(|entity| {
            (entity.position.0.raw() - (tx * world.scale() + world.scale() / 2)).abs()
        })
        .map(|entity| entity.id)
        .expect("a tree")
}

/// A tree at (10,10) to fill up on, and a second tree at (13,10) — three
/// tiles off, inside gather reach — whose seats are all held. Lets a
/// brimming carrier be ordered onto the held node with `progress` zeroed.
const BRIM_MAP: &str = r#"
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
  "GGGGGGGGGGGGGFGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGFGGFGGGGGGGG",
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
amount = 10
hp = 0
tiles = [[10,10]]
[[map.resource]]
kind = "wood"
amount = 50000
hp = 0
tiles = [[13,10]]
[[map.resource]]
kind = "wood"
amount = 50000
hp = 0
tiles = [[13,7]]
[[map.town_center]]
player = 1
x = 1
y = 1
[[map.town_center]]
player = 2
x = 20
y = 20
"#;

/// Ticks on which the newcomer takes while strictly inside another live
/// body's box — the take the all-held arm exists to forbid.
fn overlap_take_ticks(
    world: &mut World,
    newcomer: EntityId,
    others: &[EntityId],
    ticks: u32,
) -> u32 {
    let mut overlapped = 0u32;
    for _ in 0..ticks {
        world.step().expect("a tick");
        let taking = world.entity(newcomer).is_some_and(
            |entity| matches!(entity.task, Task::Gather { progress, .. } if progress.raw() > 0),
        );
        if !taking {
            continue;
        }
        let Some(here) = world.position(newcomer) else {
            continue;
        };
        for other in others {
            let (Some(a), Some(b)) = (world.position(newcomer), world.position(*other)) else {
                continue;
            };
            let _ = here;
            let touch = world.body_radius_of(newcomer) + world.body_radius_of(*other);
            if (a.0.raw() - b.0.raw()).abs() < touch && (a.1.raw() - b.1.raw()).abs() < touch {
                overlapped += 1;
                break;
            }
        }
    }
    overlapped
}

/// All seats held, a free same-kind node in reach: the arrival leaves for it
/// and never takes on the held place.
#[test]
fn all_held_retargets_when_free_in_reach() {
    let mut world = world_on(PAIR_MAP, "pair.toml");
    let scale = world.scale();
    let held = node_at(&world, 10);
    let free = node_at(&world, 14);
    assert_ne!(held, free, "two trees are needed: one held, one free");
    let holders = hold_every_seat(&mut world);
    let newcomer = spawn(
        &mut world,
        (
            Fixed::from_raw(13 * scale + scale / 2),
            Fixed::from_raw(10 * scale + scale / 2),
        ),
        9_501,
    );
    world
        .submit_checked(Command::Gather {
            villager: newcomer,
            node: held,
        })
        .expect("a gather order");
    // Orders land next tick (`command_apply`), so let the order arrive before
    // judging it.
    world.step().expect("the order lands");
    // Admitted, not answered at the door: the idle ring counts against no cap.
    assert!(
        world
            .entity(newcomer)
            .is_some_and(|entity| matches!(entity.task, Task::Gather { node, .. } if node == held)),
        "admission: newcomer task is {:?}, want Gather on {:?}",
        world.entity(newcomer).map(|entity| entity.task),
        held
    );
    let overlapped = overlap_take_ticks(&mut world, newcomer, &holders, 1_500);
    assert_eq!(
        overlapped, 0,
        "the arrival took on a held place on {overlapped} ticks instead of leaving for the free tree"
    );
    assert!(
        world
            .entity(newcomer)
            .is_some_and(|entity| matches!(entity.task, Task::Gather { node, .. } if node == free)),
        "with every seat held and a free tree in reach, the arrival leaves: {:?}",
        world.entity(newcomer).map(|entity| entity.task)
    );
}

/// All seats held, nothing free in reach: the arrival stands, keeps his
/// order, and never takes on the held place.
#[test]
fn all_held_waits_with_order_when_nothing_free_is_in_reach() {
    let mut world = world_on(LONE_MAP, "lone.toml");
    let scale = world.scale();
    let held = node_at(&world, 10);
    let holders = hold_every_seat(&mut world);
    let newcomer = spawn(
        &mut world,
        (
            Fixed::from_raw(13 * scale + scale / 2),
            Fixed::from_raw(10 * scale + scale / 2),
        ),
        9_501,
    );
    world
        .submit_checked(Command::Gather {
            villager: newcomer,
            node: held,
        })
        .expect("a gather order");
    // Orders land next tick (`command_apply`), so let the order arrive before
    // judging it.
    world.step().expect("the order lands");
    assert!(
        world
            .entity(newcomer)
            .is_some_and(|entity| matches!(entity.task, Task::Gather { node, .. } if node == held)),
        "the newcomer must be admitted onto the held node for the arrival to judge him"
    );
    let overlapped = overlap_take_ticks(&mut world, newcomer, &holders, 1_500);
    assert_eq!(
        overlapped, 0,
        "the arrival took on a held place on {overlapped} ticks instead of waiting with his order"
    );
    // Waiting is not idling: the order is kept every tick, so a freed seat is
    // retried rather than forgotten.
    assert!(
        world
            .entity(newcomer)
            .is_some_and(|entity| matches!(entity.task, Task::Gather { node, .. } if node == held)),
        "a wait keeps the order, it does not idle or wander: {:?}",
        world.entity(newcomer).map(|entity| entity.task)
    );
}

/// A brimming carrier holds his order instead of wandering it away.
/// The take arm owns a full load (`brimming → Return`, or a stand where no
/// drop site answers): the all-held wait must not answer first and send a
/// full carrier back to the tree he came from. This world names no drop
/// site, so going home is impossible and the correct answer is to stand:
/// order kept, no takes, no wandering.
///
/// Written before the change (SPEC §11, D7): without the carry guard the
/// arrival probes the tree he came from and leaves for it with a full load.
#[test]
fn all_held_brimming_carrier_holds_his_order() {
    let mut world = world_on(BRIM_MAP, "brim.toml");
    let scale = world.scale();
    let home_tree = node_at(&world, 10);
    let held = node_at(&world, 13);
    assert_ne!(held, home_tree, "a filling tree and a held tree are needed");
    let _holders = hold_every_seat_at(&mut world, 13, 10, 7_000);
    // Fills up on the open tree. With no drop site in the pack the take
    // arm cannot send him home, so he stands brimming on his own tree.
    let carrier = spawn(
        &mut world,
        (
            Fixed::from_raw(7 * scale + scale / 2),
            Fixed::from_raw(10 * scale + scale / 2),
        ),
        9_501,
    );
    world
        .submit_checked(Command::Gather {
            villager: carrier,
            node: home_tree,
        })
        .expect("a gather order");
    let cap = 10 * scale;
    let mut full_at = None;
    for _ in 0..2_000 {
        world.step().expect("a tick");
        if world.carry(carrier).raw() >= cap {
            full_at = Some(world.tick());
            break;
        }
    }
    let full_tick = full_at.expect("the carrier fills his load on the open tree");
    // Ordered onto the held tree with a full load: the wait arm stands
    // down, and the take arm has no drop site to send him to, so he stands
    // with his order instead of walking back with ten wood.
    world
        .submit_checked(Command::Gather {
            villager: carrier,
            node: held,
        })
        .expect("a gather order onto the held tree");
    world.step().expect("the order lands");
    for _ in 0..800 {
        world.step().expect("a tick");
        let task = world.entity(carrier).map(|entity| entity.task);
        assert!(
            matches!(task, Some(Task::Gather { node, .. }) if node == held),
            "a brimming carrier ordered onto an all-held node holds his order (full at {full_tick}): {task:?}"
        );
    }
}

/// An all-held arrival probes the neighbourhood on a bounded rhythm, not
/// every tick. The retarget search costs a route per candidate
/// (`nearest_like_in` → `can_reach`), so an unthrottled waiter re-pays the
/// per-tick re-plan the D182 throttle was built to stop (35 s → 400 s).
/// The probe fires only on ticks with `(tick + id) % STALLED_TICKS == 0` —
/// forty ticks of quiet stands between attempts — which doubles as the
/// stay-before-leaving delay.
///
/// Written before the change (SPEC §11, D7): the retarget tick is the
/// alignment itself, so there is no luck in the assertion.
#[test]
fn all_held_retarget_probes_on_a_bounded_rhythm() {
    let mut world = world_on(PAIR_MAP, "pair.toml");
    let scale = world.scale();
    let held = node_at(&world, 10);
    let free = node_at(&world, 14);
    assert_ne!(held, free, "two trees are needed: one held, one free");
    let _holders = hold_every_seat(&mut world);
    let newcomer_id = 9_501u32;
    let newcomer = spawn(
        &mut world,
        (
            Fixed::from_raw(13 * scale + scale / 2),
            Fixed::from_raw(10 * scale + scale / 2),
        ),
        newcomer_id,
    );
    world
        .submit_checked(Command::Gather {
            villager: newcomer,
            node: held,
        })
        .expect("a gather order");
    world.step().expect("the order lands");
    // The first tick the arrival leaves for the free tree. Unthrottled this
    // is the tick after arrival; throttled it is the first probing tick, so
    // the retarget tick itself carries the rhythm number.
    let mut retargeted = None;
    for _ in 0..600 {
        world.step().expect("a tick");
        if let Some(Task::Gather { node, .. }) = world.entity(newcomer).map(|entity| entity.task)
            && node == free
        {
            retargeted = Some(world.tick());
            break;
        }
    }
    let at = retargeted.expect("the arrival leaves for the free tree");
    // The probe fires on the rhythm tick; the re-task lands on the next
    // visible tick, so the assertion reads one behind the poll.
    assert_eq!(
        (at - 1 + u64::from(newcomer_id)) % 40,
        0,
        "the retarget probe fires on the bounded rhythm, not every tick (retargeted at tick {at})"
    );
}
