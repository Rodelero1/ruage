//! The publishability condition (D4 = B): a stranger with their own install must be able to
//! clone, build and RUN this. So the runnable artefact is itself tested, from the outside, as a
//! process — not just the library API.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use ruage_data::{ContentPack, load_civs_file};
use ruage_script::{Runner, SAVED_SESSION_VERSION, SavedSession, load_scenario_file};
use ruage_sim::World;

fn repo(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

fn units() -> PathBuf {
    repo("config/gamedata/units.toml")
}

/// The generated unit table is gitignored (D8), so these tests skip when it is absent.
fn have_units() -> bool {
    if units().exists() {
        return true;
    }
    eprintln!(
        "skipping: {} is not present (generated data, D8)",
        units().display()
    );
    false
}

fn paths() -> [String; 5] {
    [
        repo("config/sim.toml").display().to_string(),
        repo("config/map.toml").display().to_string(),
        repo("config/economy.toml").display().to_string(),
        units().display().to_string(),
        repo("config/resources.toml").display().to_string(),
    ]
}

fn run(args: &[&str]) -> String {
    let exe = env!("CARGO_BIN_EXE_ruage-headless");
    let out = Command::new(exe)
        .args(args)
        .output()
        .expect("the headless runner must be executable");
    assert!(
        out.status.success(),
        "runner failed: {}\n{}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("stdout must be UTF-8")
}

fn seeded_args(seed: &str, ticks: &str) -> Vec<String> {
    let [sim, map, economy, units, resources] = paths();
    vec![
        "--config".into(),
        sim,
        "--map".into(),
        map,
        "--economy".into(),
        economy,
        "--units".into(),
        units,
        "--resources".into(),
        resources,
        "--seed".into(),
        seed.into(),
        "--ticks".into(),
        ticks.into(),
    ]
}

fn as_refs(args: &[String]) -> Vec<&str> {
    args.iter().map(String::as_str).collect()
}

#[test]
fn runs_a_seeded_map_and_reports_tick_entities_and_hash() {
    if !have_units() {
        return;
    }
    let args = seeded_args("7", "100");
    let text = run(&as_refs(&args));
    assert!(text.contains("tick=100"), "stdout was:\n{text}");
    // 2 town centres + 3 villagers + 1 scout each = 10, plus the 118 resource nodes the map declares.
    assert!(
        text.contains("entities=128"),
        "10 player entities + 118 nodes:\n{text}"
    );
    assert!(text.contains("players=2"), "stdout was:\n{text}");
    assert!(text.contains("hash="), "stdout was:\n{text}");
}

#[test]
fn the_same_invocation_twice_gives_byte_identical_output() {
    if !have_units() {
        return;
    }
    let args = seeded_args("7", "250");
    let refs = as_refs(&args);
    assert_eq!(
        run(&refs),
        run(&refs),
        "two runs of the same command must produce identical output, hash included"
    );
}

#[test]
fn a_missing_map_is_an_error_not_a_default() {
    // D6: the CLI must not invent a map. Without --map there is nothing to seed.
    if !have_units() {
        return;
    }
    let [sim, _map, economy, units, resources] = paths();
    let out = Command::new(env!("CARGO_BIN_EXE_ruage-headless"))
        .args([
            "--config",
            &sim,
            "--economy",
            &economy,
            "--units",
            &units,
            "--resources",
            &resources,
            "--seed",
            "7",
            "--ticks",
            "10",
        ])
        .output()
        .expect("runner must be executable");
    assert!(!out.status.success(), "a missing --map must fail");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("--map"), "stderr was:\n{stderr}");
}

#[test]
fn unit_stats_are_no_longer_accepted_on_the_command_line() {
    // They were removed when seeding landed: a --speed flag is a game value invented by the CLI.
    if !have_units() {
        return;
    }
    let args = seeded_args("7", "10");
    let mut with_speed = as_refs(&args);
    with_speed.extend(["--speed", "1.35"]);
    let out = Command::new(env!("CARGO_BIN_EXE_ruage-headless"))
        .args(&with_speed)
        .output()
        .expect("runner must be executable");
    assert!(!out.status.success(), "--speed must be refused");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("--speed"), "stderr was:\n{stderr}");
}

#[test]
fn a_repeated_flag_is_refused() {
    // A silently ignored duplicate is how a benchmark ends up running 10 ticks while the
    // command line says 10,000.
    if !have_units() {
        return;
    }
    let args = seeded_args("7", "10");
    let mut doubled = as_refs(&args);
    doubled.extend(["--ticks", "20"]);
    let out = Command::new(env!("CARGO_BIN_EXE_ruage-headless"))
        .args(&doubled)
        .output()
        .expect("runner must be executable");
    assert!(!out.status.success(), "a repeated flag must fail");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("repeated"), "stderr was:\n{stderr}");
}

#[test]
fn help_prints_usage_and_succeeds() {
    let out = Command::new(env!("CARGO_BIN_EXE_ruage-headless"))
        .arg("--help")
        .output()
        .expect("runner must be executable");
    assert!(out.status.success(), "--help must exit 0");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("usage:"), "stdout was:\n{stdout}");
    assert!(
        stdout.contains("--map"),
        "usage must name the map flag:\n{stdout}"
    );
}

#[test]
fn a_units_path_that_does_not_exist_names_the_file() {
    if !have_units() {
        return;
    }
    let [sim, map, economy, _units, resources] = paths();
    let missing = Path::new("/nonexistent/units.toml");
    let out = Command::new(env!("CARGO_BIN_EXE_ruage-headless"))
        .args([
            "--config",
            &sim,
            "--map",
            &map,
            "--economy",
            &economy,
            "--units",
            missing.to_str().unwrap(),
            "--resources",
            &resources,
            "--seed",
            "7",
            "--ticks",
            "10",
        ])
        .output()
        .expect("runner must be executable");
    assert!(!out.status.success(), "a missing file must fail");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("units.toml"), "stderr was:\n{stderr}");
}

#[test]
fn a_missing_resources_file_is_an_error_not_a_default() {
    // D6: the CLI must not invent a resource table. Without one the world cannot price an order,
    // so the runner asks for the file instead of reading `config/resources.toml` behind your back.
    if !have_units() {
        return;
    }
    let [sim, map, economy, units, _resources] = paths();
    let out = Command::new(env!("CARGO_BIN_EXE_ruage-headless"))
        .args([
            "--config",
            &sim,
            "--map",
            &map,
            "--economy",
            &economy,
            "--units",
            &units,
            "--seed",
            "7",
            "--ticks",
            "10",
        ])
        .output()
        .expect("runner must be executable");
    assert!(!out.status.success(), "a missing --resources must fail");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("--resources is required"),
        "the refusal must name the flag as required, not as unknown: {stderr}"
    );
}

#[test]
fn half_a_research_table_is_an_error_and_names_the_missing_flag() {
    // Second review [112]: `--techs` without `--effects` fell through an `if let (Some, Some)` and research was simply
    // skipped - a run that looks like it researched and did not. Half a table is a mistake, so it is refused.
    if !have_units() {
        return;
    }
    let [sim, map, economy, units, resources] = paths();
    // (the flag supplied, the flag omitted, the file supplied)
    let cases = [
        ("--techs", "--effects", "config/gamedata/techs.toml"),
        ("--effects", "--techs", "config/gamedata/effects.toml"),
    ];
    for (given, omitted, file) in cases {
        let out = Command::new(env!("CARGO_BIN_EXE_ruage-headless"))
            .args([
                "--config",
                &sim,
                "--map",
                &map,
                "--economy",
                &economy,
                "--units",
                &units,
                "--resources",
                &resources,
                "--seed",
                "7",
                given,
                file,
                "--ticks",
                "10",
            ])
            .output()
            .expect("the headless runner must be executable");
        assert!(
            !out.status.success(),
            "{given} without {omitted} must be refused, not silently skipped"
        );
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains(omitted),
            "the refusal must name the missing flag {omitted}: {stderr}"
        );
    }
}

fn temp_path(tag: &str, ext: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock is after the epoch")
        .as_nanos();
    std::env::temp_dir().join(format!(
        "ruage-headless-{tag}-{}-{nanos}.{ext}",
        std::process::id()
    ))
}

fn run_output(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_ruage-headless"))
        .args(args)
        .output()
        .expect("runner must be executable")
}

fn combined(out: &std::process::Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn hash_of(stdout: &str) -> String {
    let at = stdout.find("hash=").expect("stdout names a hash");
    stdout[at + "hash=".len()..]
        .chars()
        .take(16)
        .collect::<String>()
}

/// Two identically seeded worlds under one scenario - the window's and
/// `crates/script/tests/session.rs`'s seeding: the pack's own tables, seed 7,
/// the scenario's policy.
fn seeded_world_and_runner() -> (World, Runner, ContentPack) {
    let pack = ContentPack::load(&repo("config")).expect("the pack");
    let scenario =
        load_scenario_file(&repo("config/acceptance.toml")).expect("the acceptance scenario");
    let civs = load_civs_file(&repo("config/gamedata/civs.toml")).expect("civs.toml");
    let mut world = World::new(&pack.sim, 7).expect("world");
    world
        .seed_from(&pack.map, &pack.economy, &pack.units)
        .expect("seeding");
    world.load_resources(&pack.resources).expect("resources");
    world.load_combat(&pack.combat);
    world
        .load_research(&pack.techs, &pack.effects)
        .expect("research tables");
    world.load_civs(&civs).expect("the civ table");
    world.apply_policy(&scenario.policy);
    let runner = Runner::new(&scenario, world.tick_rate_hz()).expect("a runner");
    (world, runner, pack)
}

fn step_ticks(world: &mut World, runner: &mut Runner, ticks: u64) {
    for _ in 0..ticks {
        runner.due(world);
        world.step().expect("step");
    }
}

fn write_envelope(tag: &str, world: &World, runner: &Runner, pack: &ContentPack) -> PathBuf {
    let session = SavedSession {
        version: SAVED_SESSION_VERSION,
        tick: world.tick(),
        world: world.state(pack).expect("the world writes itself down"),
        runner: Some(runner.checkpoint()),
        bare: false,
    };
    let path = temp_path(tag, "state");
    std::fs::write(&path, session.encode().expect("the session encodes"))
        .expect("the envelope writes");
    path
}

fn sim_path() -> String {
    repo("config/sim.toml").display().to_string()
}

/// The seeded side of a split run, with the full pack tables: `from_state`
/// always installs the pack's combat/research/civs tables
/// (`crates/sim/src/world/snapshot.rs`), so a seeded run without them splits
/// against a *richer* world than the straight run played - the divergence
/// is the tables, not the save. The `--state-in` side stays minimal (only
/// `--config`, the state and `--ticks`), which is the point of the mode.
fn full_seeded_args(seed: &str, ticks: &str) -> Vec<String> {
    let mut args = seeded_args(seed, ticks);
    for (flag, file) in [
        ("--combat", "config/combat.toml"),
        ("--civs", "config/gamedata/civs.toml"),
        ("--techs", "config/gamedata/techs.toml"),
        ("--effects", "config/gamedata/effects.toml"),
    ] {
        args.push(flag.into());
        args.push(repo(file).display().to_string());
    }
    // Overrides too, when the pack has one: `from_state` applies them through the pack,
    // so the seeded side must apply them through `--overrides` or the halves diverge
    // the day the file gains entries (today it is empty).
    let overrides = repo("config/overrides.toml");
    if overrides.exists() {
        args.push("--overrides".into());
        args.push(overrides.display().to_string());
    }
    args
}

#[test]
fn a_bare_state_split_run_matches_a_straight_run() {
    if !have_units() {
        return;
    }
    let state = temp_path("bare-split", "state");
    let mut first = full_seeded_args("7", "10");
    first.extend(["--state-out".into(), state.display().to_string()]);
    run(&as_refs(&first));

    let straight = run(&as_refs(&full_seeded_args("7", "20")));
    assert!(straight.contains("tick=20"), "stdout was:\n{straight}");

    let out = run_output(&[
        "--config",
        &sim_path(),
        "--state-in",
        &state.display().to_string(),
        "--ticks",
        "10",
    ]);
    assert!(
        out.status.success(),
        "a split run must succeed: {}",
        combined(&out)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("tick=20"), "stdout was:\n{stdout}");
    assert_eq!(
        hash_of(&stdout),
        hash_of(&straight),
        "10 ticks, save, load, 10 ticks must hash like 20 straight:\n{stdout}\n{straight}"
    );
    let _ = std::fs::remove_file(&state);
}

#[test]
fn an_envelope_session_continues_a_scripted_match_by_cli() {
    if !have_units() {
        return;
    }
    let (mut world, mut runner, pack) = seeded_world_and_runner();
    step_ticks(&mut world, &mut runner, 600);
    let envelope = write_envelope("cli-continue", &world, &runner, &pack);

    step_ticks(&mut world, &mut runner, 300);
    let expected = format!("{:016x}", world.state_hash());

    let acceptance = repo("config/acceptance.toml").display().to_string();
    let out = run_output(&[
        "--config",
        &sim_path(),
        "--state-in",
        &envelope.display().to_string(),
        "--script",
        &acceptance,
        "--ticks",
        "300",
    ]);
    assert!(
        out.status.success(),
        "the CLI continuation must succeed: {}",
        combined(&out)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("tick=900"), "stdout was:\n{stdout}");
    assert!(
        stdout.contains(&format!("hash={expected}")),
        "stdout was:\n{stdout}"
    );
    let _ = std::fs::remove_file(&envelope);
}

#[test]
fn an_envelope_without_script_steps_the_world_only_and_says_so() {
    if !have_units() {
        return;
    }
    let (mut world, mut runner, pack) = seeded_world_and_runner();
    step_ticks(&mut world, &mut runner, 600);
    let envelope = write_envelope("world-only-note", &world, &runner, &pack);

    let out = run_output(&[
        "--config",
        &sim_path(),
        "--state-in",
        &envelope.display().to_string(),
        "--ticks",
        "10",
    ]);
    assert!(
        out.status.success(),
        "an envelope without --script steps the world only: {}",
        combined(&out)
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("stepping the world only"),
        "the note must say it is stepping the world only, on stderr:\n{}",
        combined(&out)
    );
    let _ = std::fs::remove_file(&envelope);
}

#[test]
fn a_bare_state_with_a_script_is_refused_for_lack_of_a_runner_checkpoint() {
    if !have_units() {
        return;
    }
    let state = temp_path("bare-refused", "state");
    let mut first = seeded_args("7", "10");
    first.extend(["--state-out".into(), state.display().to_string()]);
    run(&as_refs(&first));

    let acceptance = repo("config/acceptance.toml").display().to_string();
    let out = run_output(&[
        "--config",
        &sim_path(),
        "--state-in",
        &state.display().to_string(),
        "--script",
        &acceptance,
        "--ticks",
        "10",
    ]);
    assert!(
        !out.status.success(),
        "bare world state plus --script must refuse"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("runner checkpoint"),
        "the refusal must name the missing runner checkpoint:\n{stderr}"
    );
    let _ = std::fs::remove_file(&state);
}

#[test]
fn state_in_refusals_name_what_is_missing() {
    if !have_units() {
        return;
    }
    // A missing state file is refused by name.
    let missing = temp_path("no-such-state", "state");
    let out = run_output(&[
        "--config",
        &sim_path(),
        "--state-in",
        &missing.display().to_string(),
        "--ticks",
        "10",
    ]);
    assert!(!out.status.success(), "a missing state file must fail");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains(&missing.display().to_string()),
        "the refusal must name the missing path {missing:?}:\n{stderr}"
    );

    // --state-in without --config: the pack directory comes from --config.
    let out = run_output(&[
        "--state-in",
        &missing.display().to_string(),
        "--ticks",
        "10",
    ]);
    assert!(
        !out.status.success(),
        "--state-in without --config must fail"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("--config"),
        "the refusal must name --config:\n{stderr}"
    );

    // A seeding flag beside --state-in: refused by name, never silently dropped -
    // the loaded world plays the pack's tables, not the named file's.
    let out = run_output(&[
        "--config",
        &sim_path(),
        "--state-in",
        &missing.display().to_string(),
        "--ticks",
        "10",
        "--combat",
        "config/combat.toml",
    ]);
    assert!(
        !out.status.success(),
        "a seeding flag with --state-in must fail"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("--combat") && stderr.contains("cannot be combined with --state-in"),
        "the refusal must name the flag and the combination:\n{stderr}"
    );

    // --state-in without --ticks: refused even though the state loads.
    let state = temp_path("bare-no-ticks", "state");
    let mut first = seeded_args("7", "10");
    first.extend(["--state-out".into(), state.display().to_string()]);
    run(&as_refs(&first));
    let out = run_output(&[
        "--config",
        &sim_path(),
        "--state-in",
        &state.display().to_string(),
    ]);
    assert!(
        !out.status.success(),
        "--state-in without --ticks must fail"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("--state-in") && stderr.contains("--ticks"),
        "the refusal must name --state-in and --ticks:\n{stderr}"
    );
    let _ = std::fs::remove_file(&state);
}

#[test]
fn an_envelope_under_a_changed_scenario_refuses_on_fingerprint() {
    if !have_units() {
        return;
    }
    let (mut world, mut runner, pack) = seeded_world_and_runner();
    step_ticks(&mut world, &mut runner, 600);
    let envelope = write_envelope("fingerprint", &world, &runner, &pack);

    // The modified copy: the acceptance shape with one rule cooldown changed
    // in its personality beside it, so the loader reads it and only the
    // checkpoint fingerprint can refuse.
    let dir = temp_path("modified-scenario", "");
    let ai_dir = dir.join("ai");
    std::fs::create_dir_all(&ai_dir).expect("the modified scenario's ai dir");
    let base = std::fs::read_to_string(repo("config/ai/base.toml")).expect("base.toml reads");
    let modified_base = base.replacen("cooldown_seconds = 4.0", "cooldown_seconds = 9.0", 1);
    assert_ne!(modified_base, base, "a cooldown was actually changed");
    std::fs::write(ai_dir.join("base.toml"), modified_base).expect("the modified base writes");
    let scenario_path = dir.join("acceptance.toml");
    std::fs::copy(repo("config/acceptance.toml"), &scenario_path)
        .expect("the acceptance copy writes");

    let out = run_output(&[
        "--config",
        &sim_path(),
        "--state-in",
        &envelope.display().to_string(),
        "--script",
        &scenario_path.display().to_string(),
        "--ticks",
        "10",
    ]);
    assert!(
        !out.status.success(),
        "a changed scenario must refuse the checkpoint"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("fingerprint"),
        "the refusal must be the fingerprint mismatch:\n{stderr}"
    );
    assert!(
        stderr.contains(&envelope.display().to_string()),
        "the refusal must name the state file it refused:\n{stderr}"
    );
    let _ = std::fs::remove_file(&envelope);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A runnerless envelope still carries a tick claim, and a wrong one means the
/// envelope and its payload were not written together - refused as corrupt even
/// though no checkpoint is involved. (The bare split-run test is the negative
/// control: bare bytes name no tick and are accepted at any world tick.)
#[test]
fn a_runnerless_envelope_with_a_wrong_tick_is_refused_as_corrupt() {
    if !have_units() {
        return;
    }
    let (world, _runner, pack) = seeded_world_and_runner();
    let session = SavedSession {
        version: SAVED_SESSION_VERSION,
        tick: world.tick() + 999,
        world: world.state(&pack).expect("the world writes itself down"),
        runner: None,
        bare: false,
    };
    let path = temp_path("runnerless-tick", "state");
    std::fs::write(&path, session.encode().expect("the session encodes"))
        .expect("the runnerless envelope writes");

    let out = run_output(&[
        "--config",
        &sim_path(),
        "--state-in",
        &path.display().to_string(),
        "--ticks",
        "10",
    ]);
    assert!(
        !out.status.success(),
        "a runnerless envelope with a wrong tick must refuse"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("corrupt envelope") && stderr.contains(&path.display().to_string()),
        "the refusal must call it corrupt and name the file:\n{stderr}"
    );
    let _ = std::fs::remove_file(&path);
}
