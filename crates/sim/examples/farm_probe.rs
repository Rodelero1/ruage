//! **Farm economy probe**: ticks for a lone farmer to fill a base carry and bank it.
//!
//! Run: `cargo run --release -p ruage-sim --example farm_probe`
//!
//! Scene (fixed, deterministic): seed 7 seeded world; player 1's first villager builds a farm
//! on the first `site_fits` tile of the ring search around (16, 16) — the `tests/gather.rs`
//! `a_finished_farm` scene, beside the town centre — then gathers it alone. Prints one line:
//! the site, the farmer's start tile, ticks from the gather order to the first whole food,
//! to the order's carry cap, and to the deposit (carry back to zero), plus the wall-clock seconds
//! for a fixed 60,000-tick run from the gather order. Same seed and data on every run, so
//! HEAD-vs-diff comparisons are the A/B. At HEAD (pre-spot-cycle) the farmer freezes beside
//! the farm after one food: `full`/`deposit` never fire inside the 60,000 ticks.

use std::path::PathBuf;
use std::time::Instant;

use ruage_sim::{Command, EntityKind, Task, World};

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let config = root.join("config");
    let resources =
        ruage_data::load_resources_file(&config.join("resources.toml")).expect("resources");
    let settings = ruage_data::load_sim_file(&config.join("sim.toml")).expect("sim");
    let map = ruage_data::load_map_file(&config.join("map.toml"), &resources).expect("map");
    let economy = ruage_data::load_economy_file(&config.join("economy.toml")).expect("economy");
    let units = ruage_data::load_units_file(&config.join("gamedata/units.toml")).expect("units");

    let mut world = World::new(&settings, 7).expect("world");
    world.seed_from(&map, &economy, &units).expect("seed");
    world.load_resources(&resources).expect("resources");
    let farm_unit = world.farm_unit().expect("the pack names a farm");
    let scale = world.scale();

    let villager = world
        .entities()
        .iter()
        .find(|e| e.kind == EntityKind::Unit && e.player == 1)
        .expect("player 1 villager")
        .id;
    let mut site = None;
    'ring: for radius in 2..12u16 {
        for dy in 0..=radius {
            for dx in 0..=radius {
                for candidate in [
                    (16u16.saturating_add(dx), 16u16.saturating_add(dy)),
                    (16u16.saturating_sub(dx), 16u16.saturating_add(dy)),
                    (16u16.saturating_add(dx), 16u16.saturating_sub(dy)),
                    (16u16.saturating_sub(dx), 16u16.saturating_sub(dy)),
                ] {
                    if world.site_fits(1, farm_unit, candidate) {
                        site = Some(candidate);
                        break 'ring;
                    }
                }
            }
        }
    }
    let site = site.expect("free ground");
    world
        .submit_checked(Command::Build {
            villager,
            unit: farm_unit,
            at: site,
        })
        .expect("build order");
    world.step().expect("tick");
    let farm = world
        .entities()
        .iter()
        .filter(|e| e.kind == EntityKind::Building && e.unit == Some(farm_unit))
        .map(|e| e.id)
        .next()
        .expect("the site");
    for _ in 0..4_000 {
        if world.entity(farm).is_some_and(|e| e.construction.is_none()) {
            break;
        }
        world.step().expect("tick");
    }
    assert!(
        world.entity(farm).is_some_and(|e| e.construction.is_none()),
        "farm built"
    );

    world
        .submit_checked(Command::Gather {
            villager,
            node: farm,
        })
        .expect("gather order");
    let start_tick = world.tick();
    let start_pos = world.position(villager);
    let mut first_at = None;
    let mut full_at = None;
    let mut deposit_at = None;
    // The full threshold is the landed order's carry cap, read after the first
    // step (when the order has applied) rather than a hard-coded load.
    let mut carry_cap: Option<u32> = None;
    let began = Instant::now();
    for _ in 0..60_000 {
        world.step().expect("tick");
        if carry_cap.is_none() {
            carry_cap = match world.entity(villager).map(|entity| entity.task) {
                Some(Task::Gather { carry_cap: cap, .. }) => Some(cap),
                other => panic!("the gather order did not land on the first tick: {other:?}"),
            };
        }
        let carry = world.carry(villager).raw();
        if first_at.is_none() && carry >= scale {
            first_at = Some(world.tick() - start_tick);
        }
        if full_at.is_none()
            && carry >= i64::from(carry_cap.expect("read on the first tick")) * scale
        {
            full_at = Some(world.tick() - start_tick);
        }
        if deposit_at.is_none() && full_at.is_some() && carry == 0 {
            deposit_at = Some(world.tick() - start_tick);
        }
    }
    println!(
        "farm_probe seed=7 site={site:?} start_tiles={:?} first={first_at:?} full={full_at:?} deposit={deposit_at:?} wall_60k_s={:.2}",
        start_pos.map(|p| (p.0.raw() / scale, p.1.raw() / scale)),
        began.elapsed().as_secs_f64()
    );
}
