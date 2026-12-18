//! Headless runner: seed a world from config, optionally play a scripted scenario, report the state.
//!
//! This is the smallest thing that makes "can be cloned, built and run" true, and it is how a
//! replay is checked from the outside: two runs of the same command must print the same hash, and
//! a mismatch is a bug rather than bad luck.
//!
//! Usage:
//!   ruage-headless --config config/sim.toml --map config/map.toml \
//!                  --economy config/economy.toml --units config/gamedata/units.toml \
//!                  --resources config/resources.toml \
//!                  --combat config/combat.toml --script config/scenario.toml --seed 7
//!
//!   --ticks N        run exactly N ticks (instead of the script's length)
//!   --report S       print the state every S seconds of match time
//!
//! There are no default game values, and nothing about units is accepted on the command line: who
//! starts, where, and with what stats comes from the map, the economy and the unit table (D6). A
//! `--speed` flag would be a number invented by the CLI. A repeated flag is refused for the same
//! reason: silently taking the first is how a run of 10 ticks is reported as 10,000.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

use ruage_data::{
    load_civs_file, load_combat_file, load_economy_file, load_effects_file, load_map_file,
    load_overrides_file, load_resources_file, load_sim_file, load_techs_file, load_units_file,
};
use ruage_script::{Outcome, Runner, SavedSession, describe, load_scenario_file};
use ruage_sim::World;

const USAGE: &str = "usage: ruage-headless --config <sim.toml> --map <map.toml> \
                     --economy <economy.toml> --units <units.toml> \
                     --resources <resources.toml> \
                     [--combat <combat.toml>] [--civs <civs.toml>] \
                     [--overrides <overrides.toml>] [--techs <techs.toml>] \
                     [--effects <effects.toml>] [--script <scenario.toml>] \
                     [--ticks <n>] [--report <seconds>] [--dump <entities.csv>] \
                     [--state-in <state>] [--state-out <state>] --seed <u64>.\n\
                      With --state-in, --map/--economy/--units/--resources/--combat/\n\
                      --techs/--effects/--civs/--overrides/--seed cannot be combined with it\n\
                      (the loaded world carries the pack's tables); --ticks is required\n\
                      and --script, --report, --dump and --state-out still apply.";

const KNOWN: [&str; 18] = [
    "--config",
    "--map",
    "--economy",
    "--units",
    "--resources",
    "--combat",
    "--techs",
    "--effects",
    "--civs",
    "--overrides",
    "--script",
    "--seed",
    "--ticks",
    "--report",
    "--dump",
    "--state-out",
    "--state-in",
    "--help",
];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }

    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            eprintln!("{USAGE}");
            ExitCode::FAILURE
        }
    }
}

/// Strict flag parsing: unknown, valueless, missing and repeated flags are all errors.
fn parse(args: &[String]) -> Result<BTreeMap<&str, &str>, String> {
    let mut out = BTreeMap::new();
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        let Some(&name) = KNOWN.iter().find(|k| **k == flag) else {
            return Err(format!("{flag} is not a known flag"));
        };
        let value = args
            .get(i + 1)
            .ok_or_else(|| format!("{name} needs a value"))?;
        if out.insert(name, value.as_str()).is_some() {
            return Err(format!("{name} is repeated"));
        }
        i += 2;
    }
    Ok(out)
}

fn required<'a>(args: &BTreeMap<&'a str, &'a str>, name: &str) -> Result<&'a str, String> {
    args.get(name)
        .copied()
        .ok_or_else(|| format!("{name} is required"))
}

fn number<T: std::str::FromStr>(args: &BTreeMap<&str, &str>, name: &str) -> Result<T, String>
where
    T::Err: std::fmt::Display,
{
    required(args, name)?
        .parse()
        .map_err(|err| format!("{name}: {err}"))
}

fn run(args: &[String]) -> Result<(), String> {
    let parsed = parse(args)?;

    // `--state-in` branches before any seeding input is required: a saved world already carries
    // its map, economy and tables, so the mode needs only `--config` (whose directory names the
    // pack), the state file and `--ticks`. Both branches hand one `(world, runner, ticks)` to
    // the shared tail below, so reporting, `--dump`, `--state-out` and the final hash line are
    // the same code on a seeded world and on a loaded one.
    let (mut world, mut runner, ticks) = match parsed.get("--state-in") {
        Some(state_path) => load_saved_world(&parsed, state_path)?,
        None => {
            let settings = load_sim_file(Path::new(required(&parsed, "--config")?))
                .map_err(|err| format!("{err}"))?;
            // The pack first: the map names its resources, and only the pack knows their columns.
            let resources = load_resources_file(Path::new(required(&parsed, "--resources")?))
                .map_err(|err| format!("{err}"))?;
            let map = load_map_file(Path::new(required(&parsed, "--map")?), &resources)
                .map_err(|err| format!("{err}"))?;
            let economy = load_economy_file(Path::new(required(&parsed, "--economy")?))
                .map_err(|err| format!("{err}"))?;
            let mut units = load_units_file(Path::new(required(&parsed, "--units")?))
                .map_err(|err| format!("{err}"))?;
            // Hand-written overrides, if the run was given them. Every value replaced is printed with its old
            // and new form: an override nobody can see is indistinguishable from a bug (D45).
            if let Some(path) = parsed.get("--overrides") {
                let overrides =
                    load_overrides_file(Path::new(path)).map_err(|err| format!("{err}"))?;
                for line in overrides
                    .apply_units(&mut units)
                    .map_err(|err| format!("{err}"))?
                {
                    eprintln!("override {line}");
                }
            }
            let seed: u64 = number(&parsed, "--seed")?;

            // The scenario is read **before** the world is seeded: it carries the AI's villager shares (D94), and those apply to
            // the world the match is played in.
            let scenario = match parsed.get("--script") {
                Some(path) => {
                    Some(load_scenario_file(Path::new(path)).map_err(|err| err.to_string())?)
                }
                None => None,
            };

            let mut world = World::new(&settings, seed).map_err(|err| format!("{err}"))?;
            world
                .seed_from(&map, &economy, &units)
                .map_err(|err| format!("{err}"))?;
            // **A mismatch is an error, not a panic** (D128): every other load in this runner propagates, and a runner that dies on a
            // pack it could have explained is a runner that hides the reason.
            world
                .load_resources(&resources)
                .map_err(|err| format!("{err}"))?;
            // The share table is behaviour and travels with the personality (D94). A run with no scenario has no AI, and so
            // installs no shares - rather than reading a table from a file nothing consumes.
            if let Some(scenario) = &scenario {
                world.apply_policy(&scenario.policy);
            }
            if let Some(path) = parsed.get("--combat") {
                let combat = load_combat_file(Path::new(path)).map_err(|err| format!("{err}"))?;
                world.load_combat(&combat);
            }
            // Research is optional like combat: a run that never researches does not need the tables, and a
            // run that does gets a refusal rather than a guess.
            match (parsed.get("--techs"), parsed.get("--effects")) {
                (Some(techs), Some(effects)) => {
                    let techs =
                        load_techs_file(Path::new(techs)).map_err(|err| format!("{err}"))?;
                    let effects =
                        load_effects_file(Path::new(effects)).map_err(|err| format!("{err}"))?;
                    world
                        .load_research(&techs, &effects)
                        .map_err(|err| format!("{err}"))?;
                }
                (None, None) => {}
                // **Half a table is not a table** (second review [112]): `if let (Some, Some)` let a run name one file and skip
                // research entirely, so the match looked researched and was not - a silent difference in behaviour for a typo.
                // Naming the missing flag is the whole fix; guessing the other file would be worse than refusing.
                (Some(_), None) => {
                    return Err(
                "--techs needs --effects: research is a tech table plus the effects it applies, and a run with one of \
                 them used to skip research without saying so"
                    .to_owned(),
            );
                }
                (None, Some(_)) => {
                    return Err(
                "--effects needs --techs: research is a tech table plus the effects it applies, and a run with one of \
                 them used to skip research without saying so"
                    .to_owned(),
            );
                }
            }
            // The civ table is what turns content's civ name into restrictions, so it is optional in the same
            // way: a run that names a civ but supplies no table is refused rather than played unrestricted.
            if let Some(path) = parsed.get("--civs") {
                let civs = load_civs_file(Path::new(path)).map_err(|err| format!("{err}"))?;
                world.load_civs(&civs).map_err(|err| format!("{err}"))?;
            }

            // **One definition of "how long is this match"** (second review [74] [173] [184]): the scenario bounds its own
            // tick count where the rate is known, so a huge duration is refused instead of saturating to `i64::MAX`.
            let mut runner: Option<Runner> = None;
            let mut ticks_from_script: Option<u64> = None;
            if let Some(scenario) = &scenario {
                ticks_from_script = Some(scenario.ticks(world.tick_rate_hz())?);
                runner = Some(Runner::new(scenario, world.tick_rate_hz())?);
            }

            let ticks: u64 = match parsed.get("--ticks") {
                Some(_) => number(&parsed, "--ticks")?,
                None => match ticks_from_script {
                    Some(from_script) => from_script,
                    None => return Err("--ticks is required when there is no --script".to_owned()),
                },
            };
            (world, runner, ticks)
        }
    };

    let report_every: Option<u64> = match parsed.get("--report") {
        Some(_) => {
            let seconds: f64 = number(&parsed, "--report")?;
            // `is_finite` first: NaN is neither greater nor less than zero, and `seconds <= 0.0`
            // alone would let it through.
            if !seconds.is_finite() || seconds <= 0.0 {
                return Err("--report needs a positive number of seconds".to_owned());
            }
            Some(((seconds * f64::from(world.tick_rate_hz())).round() as u64).max(1))
        }
        None => None,
    };

    for _ in 0..ticks {
        if let Some(runner) = runner.as_mut() {
            runner.due(&mut world);
        }
        world
            .step()
            .map_err(|err| format!("tick {}: {err}", world.tick()))?;
        if report_every.is_some_and(|every| world.tick().is_multiple_of(every)) {
            report(&world);
        }
    }

    // **The world written down** (P1, D235): the state the engine loads, so a tool-side converter has a target and a
    // running match has a snapshot. The pack is loaded from the `--config` file's own directory, because a state names the
    // pack it was written under and a load refuses another.
    if let Some(path) = parsed.get("--state-out") {
        let config = parsed
            .get("--config")
            .ok_or("--state-out needs --config: the state names the pack it was written under")?;
        let dir = Path::new(config)
            .parent()
            .ok_or("--config has no directory")?;
        let pack = ruage_data::ContentPack::load(dir).map_err(|err| format!("{err}"))?;
        let started = std::time::Instant::now();
        let bytes = world.state(&pack).map_err(|err| format!("{err}"))?;
        let write = started.elapsed();
        std::fs::write(path, &bytes).map_err(|err| format!("state {path}: {err}"))?;
        // Read back through the engine's own load: a file written and never read is not a state, and the load is the check
        // that the write is complete.
        let started = std::time::Instant::now();
        ruage_sim::World::from_state(&pack, &bytes).map_err(|err| format!("{err}"))?;
        let read = started.elapsed();
        println!(
            "state={path} bytes={} write_us={} read_us={}",
            bytes.len(),
            write.as_micros(),
            read.as_micros()
        );
    }

    // A picture of the world, for a person rather than a test: one line per entity, in tile coordinates, so the map can
    // be drawn outside the engine (the `frame` bin draws pixels; this answers "where is everything").
    if let Some(path) = parsed.get("--dump") {
        let mut out = String::from("kind,player,id,unit,slot,x,y,amount,hp,carry,path,task\n");
        let scale = world.scale() as f64;
        for entity in world.entities() {
            let kind = match entity.kind {
                ruage_sim::EntityKind::Unit => "unit",
                ruage_sim::EntityKind::Building => "building",
                ruage_sim::EntityKind::Resource(_) => "resource",
                ruage_sim::EntityKind::Projectile => "projectile",
            };
            // A resource node has no unit id of its own: its identity is the stockpile column it fills, which is what a
            // picture (and a balance question) needs.
            let slot = match entity.kind {
                ruage_sim::EntityKind::Resource(slot) => slot,
                _ => 255,
            };
            let mut task = format!("{:?}", entity.task)
                .split([' ', '{'])
                .next()
                .unwrap_or("?")
                .to_owned();
            // Which node the work points at, so a jammed economy can be *seen*: nineteen villagers "gathering" at the
            // same tile is a different bug depending on whether they all point at one dead bush or at nineteen.
            let target = match entity.task {
                ruage_sim::Task::Gather { node, .. } => Some(format!("@{node:?}")),
                ruage_sim::Task::Return { drop, .. } => Some(format!(">{drop:?}")),
                _ => None,
            };
            if let Some(target) = target {
                task.push_str(&target);
            }
            out.push_str(&format!(
                "{kind},{},{},{},{slot},{:.2},{:.2},{:.2},{},{:.2},{},{task}\n",
                entity.player,
                entity.id.0,
                entity.unit.unwrap_or(0),
                entity.position.0.raw() as f64 / scale,
                entity.position.1.raw() as f64 / scale,
                entity.amount.raw() as f64 / scale,
                entity.hp,
                entity.carry.raw() as f64 / scale,
                world.path_length(entity.id),
            ));
        }
        if let Err(err) = std::fs::write(path, out) {
            return Err(format!("dump {path}: {err}"));
        }
    }

    if let Some(runner) = runner.as_ref() {
        // Rules are reported separately, and *with their firing counts*: a rule that never fires and a rule that fires
        // and cannot run are different bugs, and the headless used to be silent about both (2026-10-29).
        if runner.fired_times.iter().any(|count| *count > 0) {
            println!("rule firings: {:?}", runner.fired_times);
        }
        for (seconds, why) in &runner.rule_refusals {
            println!("rule at {seconds:>7.1}s refused: {why}");
        }
        // The engine's own last refusal: a share assignment that could not start is not a *rule* refusal, and it was
        // invisible in every report so far.
        if let Some((id, why, tick)) = world.last_refusal() {
            println!(
                "last engine refusal: entity {} at {:.1}s: {why}",
                id.0,
                tick as f64 / f64::from(world.tick_rate_hz())
            );
        }
        for (seconds, outcome) in &runner.outcomes {
            if *outcome != Outcome::Ran {
                println!("step at {seconds:>7.1}s {}", describe(outcome));
            }
        }
    }

    let players = world
        .entities()
        .iter()
        .map(|entity| entity.player)
        .filter(|player| *player != 0)
        .max()
        .unwrap_or(0);

    // `repaths` counts the routes the engine had to plan again, which is the one reaction D279 kept.
    // `plans` counts every route plan, so a cost A/B says which half moved (probes vs replans).
    println!(
        "tick={} entities={} players={} hash={:016x} repaths={} plans={}",
        world.tick(),
        world.entities().len(),
        players,
        world.state_hash(),
        world.repaths(),
        world.routes_planned()
    );
    Ok(())
}

/// Load the world (and, when the envelope carries one and `--script` names
/// its scenario, the runner) a `--state-in` run continues from.
///
/// The pack is loaded from the `--config` file's own directory, exactly as
/// the `--state-out` tail derives it: a state names the pack it was written
/// under and a load refuses another. `--ticks` is always required here -
/// a scenario's duration counts from tick 0, so it cannot bound a
/// continuation that starts mid-match - and the refusal names the loaded
/// tick. A bare state plus `--script` is refused rather than played: bare
/// bytes carry no runner checkpoint, so the script's steps would re-fire
/// from the top against a mid-match world. An envelope without `--script`
/// steps the world only, and says so, because the scripted orders due
/// after the save will not fire.
fn load_saved_world(
    parsed: &BTreeMap<&str, &str>,
    state_path: &str,
) -> Result<(World, Option<Runner>, u64), String> {
    // **Seeding flags refuse, never silently drop**: this runner's rule is that a flag
    // naming a table the run does not play is an error, not a no-op (the half-table
    // refusal in the seeded branch). The loaded world carries the pack's tables, so a
    // `--combat` here could only ever be a lie about what is playing.
    const SEEDING_FLAGS: [&str; 10] = [
        "--seed",
        "--map",
        "--economy",
        "--units",
        "--resources",
        "--combat",
        "--techs",
        "--effects",
        "--civs",
        "--overrides",
    ];
    if let Some(flag) = SEEDING_FLAGS
        .iter()
        .find(|flag| parsed.contains_key(**flag))
    {
        return Err(format!(
            "{flag} cannot be combined with --state-in: the loaded world carries the \
             pack's map, economy and tables - drop the seeding flags (--script, \
             --report, --dump and --state-out still apply)"
        ));
    }
    let config = parsed.get("--config").copied().ok_or_else(|| {
        "--state-in needs --config: the pack directory is taken from the config file's directory"
            .to_owned()
    })?;
    let dir = Path::new(config)
        .parent()
        .ok_or("--config has no directory")?;
    let pack = ruage_data::ContentPack::load(dir).map_err(|err| format!("{err}"))?;
    let bytes = std::fs::read(state_path).map_err(|err| format!("state {state_path}: {err}"))?;
    let session =
        SavedSession::decode(&bytes).map_err(|err| format!("state {state_path}: {err}"))?;
    let world = World::from_state(&pack, &session.world)
        .map_err(|err| format!("state {state_path}: {err}"))?;
    // The envelope tick is the writer's claim about this world; a mismatch means the
    // envelope and its payload were not written together. Keyed on the decoded form
    // (`bare`), not on the runner's presence: a runnerless envelope carries a tick
    // claim too. Bare decodes name tick 0 and have no envelope tick to check.
    if !session.bare && session.tick != world.tick() {
        return Err(format!(
            "state {state_path}: corrupt envelope - envelope tick {} but world tick {}",
            session.tick,
            world.tick()
        ));
    }

    let ticks: u64 = match parsed.get("--ticks") {
        Some(_) => number(parsed, "--ticks")?,
        None => {
            return Err(format!(
                "--ticks is required with --state-in: the loaded world is at tick {}, so \
                 the continuation length must be named",
                world.tick()
            ));
        }
    };

    let mut runner = None;
    match (session.runner, parsed.get("--script")) {
        (Some(checkpoint), Some(script)) => {
            let scenario = load_scenario_file(Path::new(script)).map_err(|err| err.to_string())?;
            let mut restored = Runner::new(&scenario, world.tick_rate_hz())?;
            restored
                .restore_checkpoint(&checkpoint)
                .map_err(|err| format!("state {state_path}: {err}"))?;
            runner = Some(restored);
        }
        (Some(_), None) => {
            eprintln!(
                "note: stepping the world only: the saved session's runner checkpoint is \
                 not restored without --script, so scripted orders due after the save \
                 will not fire"
            );
        }
        (None, Some(_)) => {
            return Err(
                "--script needs a session state with a runner checkpoint: bare world \
                 state has none, so there are no scripted orders to resume"
                    .to_owned(),
            );
        }
        (None, None) => {}
    }
    Ok((world, runner, ticks))
}

fn report(world: &World) {
    let seconds = world.tick() as f64 / f64::from(world.tick_rate_hz());
    let units = world
        .entities()
        .iter()
        .filter(|entity| entity.kind == ruage_sim::EntityKind::Unit)
        .count();
    let buildings = world
        .entities()
        .iter()
        .filter(|entity| entity.kind == ruage_sim::EntityKind::Building)
        .count();
    // The resources printed are the ones the pack defines, in slot order: the runner has no list of
    // its own, so a pack of our own reports its own names (D17).
    let stocks = world
        .resources()
        .map(|resources| {
            (0..resources.count())
                .filter_map(|slot| {
                    let name = resources.name(slot)?;
                    Some(format!("{name} {:>4}", world.stock(1, slot)))
                })
                .collect::<Vec<_>>()
                .join("  ")
        })
        .unwrap_or_default();
    println!("{seconds:>7.1}s  {stocks}  units {units:>3}  buildings {buildings:>2}");
}
