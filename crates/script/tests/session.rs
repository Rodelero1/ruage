//! The saved-session envelope: a match session is the world *and* the runner's
//! schedule, because a world-only load cannot resume scripted orders faithfully.
//! Bare `--state-out` world bytes remain the engine format (D235) and decode as
//! runnerless sessions for headless repro.

use std::collections::BTreeMap;
use std::path::PathBuf;

use ruage_data::{ContentPack, load_civs_file};
use ruage_script::{
    Outcome, Runner, RunnerCheckpoint, SAVED_SESSION_VERSION, SavedSession, load_scenario_file,
    load_scenario_str,
};
use ruage_sim::World;

fn repo(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

fn a_checkpoint() -> RunnerCheckpoint {
    RunnerCheckpoint {
        scenario_fingerprint: 42,
        next: 1,
        fired: BTreeMap::from([(0, 10), (1, 30)]),
        fired_times: vec![3, 2],
        rule_refusals: vec![(1.5, "no wood".to_owned())],
        outcomes: vec![(1.0, Outcome::Ran)],
    }
}

#[test]
fn encode_then_decode_round_trips_every_field() {
    let session = SavedSession {
        version: SAVED_SESSION_VERSION,
        tick: 12_345,
        world: vec![0xDE, 0xAD, 0xBE, 0xEF, 0, 1, 2, 255],
        runner: Some(a_checkpoint()),
        bare: false,
    };

    let bytes = session.encode().expect("a session encodes");
    // The world field rides MessagePack `bin` (0xc4/0xc5/0xc6), not a seq of
    // integers: dropping the `serde_bytes` attribute would silently restore
    // the ~1.5x array encoding while every round-trip still passed.
    let payload = bytes.strip_prefix(MAGIC).expect("the magic heads it");
    let key: &[u8] = b"\xa5world";
    let at = payload
        .windows(key.len())
        .position(|window| window == key)
        .expect("the world key is in the payload");
    assert!(
        matches!(payload[at + key.len()], 0xc4 | 0xc5 | 0xc6),
        "world must encode as msgpack bin, got byte {:#04x} after its key",
        payload[at + key.len()]
    );
    let decoded = SavedSession::decode(&bytes).expect("an encoded session decodes");

    assert_eq!(decoded, session);
}

#[test]
fn an_unknown_envelope_version_is_refused_by_name() {
    let from_the_future = SavedSession {
        version: 99,
        tick: 7,
        world: vec![1, 2, 3],
        runner: None,
        bare: false,
    };
    let bytes = from_the_future.encode().expect("a session encodes");

    let err = SavedSession::decode(&bytes)
        .expect_err("a version this build does not read must be refused, not fallen back");

    assert!(
        err.contains("99"),
        "the refusal must name the version it refused: {err}"
    );
}

#[test]
fn arbitrary_bytes_decode_as_a_bare_runnerless_session() {
    let bare = b"bare --state-out world bytes, written by the engine alone (D235)".to_vec();

    let decoded = SavedSession::decode(&bare).expect("bare bytes are a runnerless session");

    assert_eq!(decoded.version, SAVED_SESSION_VERSION);
    assert_eq!(
        decoded.tick, 0,
        "a bare decode names no tick: it lives in the world bytes"
    );
    assert_eq!(decoded.world, bare, "the world bytes survive untouched");
    assert_eq!(decoded.runner, None);
    assert!(decoded.bare, "arbitrary bytes decode as the bare form");
}

/// **The wire magic, pinned as bytes**: the envelope format boundary is these
/// eight bytes, so the tests name them rather than borrow the constant.
const MAGIC: &[u8] = b"RUAGES1\0";

#[test]
fn a_truncated_envelope_is_refused_as_corrupt_not_read_as_bare() {
    let session = SavedSession {
        version: SAVED_SESSION_VERSION,
        tick: 42,
        world: vec![7u8; 512],
        runner: Some(a_checkpoint()),
        bare: false,
    };
    let bytes = session.encode().expect("a session encodes");
    // Cut mid-payload: the magic and half the MessagePack survive.
    let cut = &bytes[..bytes.len() / 2];

    let err = SavedSession::decode(cut)
        .expect_err("a truncated envelope must refuse, never fall back to bare");

    assert!(err.contains("corrupt"), "the refusal says corrupt: {err}");
}

#[test]
fn a_partial_magic_header_is_refused_as_corrupt_not_read_as_bare() {
    // Every proper non-empty prefix of the magic, and the empty file. None of
    // these can be a bare world (a MessagePack map never opens with 0x52 'R'),
    // so each is a torn envelope header, refused - not a runnerless session.
    for bytes in [&b""[..], &b"R"[..], &b"RUAG"[..], &b"RUAGES1"[..]] {
        let err = SavedSession::decode(bytes)
            .expect_err("a partial magic header must refuse, never fall back to bare");
        assert!(err.contains("corrupt"), "bytes {bytes:?}: {err}");
    }
}

#[test]
fn a_future_envelope_with_renamed_fields_is_refused_not_read_as_bare() {
    let session = SavedSession {
        version: SAVED_SESSION_VERSION,
        tick: 42,
        world: vec![7u8; 64],
        runner: Some(a_checkpoint()),
        bare: false,
    };
    let bytes = session.encode().expect("a session encodes");
    // Rename the "world" key the way a future format version might, at the
    // wire level: rmp-serde 1.3 ships no Value type to do it typed, and the
    // key is one fixed MessagePack fixstr (0xa5 + "world" -> 0xab +
    // "world_bytes"). The fixture's world bytes are all 7s, so the key is the
    // only occurrence - asserted, not assumed.
    let key: &[u8] = b"\xa5world";
    assert_eq!(
        bytes.windows(key.len()).filter(|w| *w == key).count(),
        1,
        "the world key occurs exactly once in the payload"
    );
    let at = bytes
        .windows(key.len())
        .position(|w| w == key)
        .expect("the payload names its world key");
    let mut renamed = bytes;
    renamed.splice(at..at + key.len(), b"\xabworld_bytes".iter().copied());
    if !renamed.starts_with(MAGIC) {
        renamed.splice(0..0, MAGIC.iter().copied());
    }

    let err = SavedSession::decode(&renamed)
        .expect_err("an envelope with renamed fields must refuse, never fall back to bare");

    assert!(err.contains("corrupt"), "the refusal says corrupt: {err}");
}

/// Two identically seeded worlds under one scenario: the pack's own tables,
/// seed 7, the scenario's policy - the window's `step` seeding, the headless
/// runner's likewise.
fn seeded_world(
    pack: &ContentPack,
    civs: &ruage_data::Civs,
    scenario: &ruage_script::Scenario,
) -> (World, Runner) {
    let mut world = World::new(&pack.sim, 7).expect("world");
    world
        .seed_from(&pack.map, &pack.economy, &pack.units)
        .expect("seeding");
    world.load_resources(&pack.resources).expect("resources");
    world.load_combat(&pack.combat);
    world
        .load_research(&pack.techs, &pack.effects)
        .expect("research tables");
    world.load_civs(civs).expect("the civ table");
    world.apply_policy(&scenario.policy);
    let runner = Runner::new(scenario, world.tick_rate_hz()).expect("a runner");
    (world, runner)
}

fn run_ticks(world: &mut World, runner: &mut Runner, ticks: u64) {
    for _ in 0..ticks {
        runner.due(world);
        world.step().expect("step");
    }
}

/// Two identically seeded worlds run the acceptance scenario. At tick 600 the
/// first is written as a session (world bytes + runner checkpoint); the second
/// is rebuilt from that session alone, its runner restored, and both run on:
/// the hashes and the checkpoints must still agree 300 ticks later, which is
/// what "the save resumes the match" means.
#[test]
fn a_saved_session_continues_exactly_like_the_uninterrupted_match() {
    let units = repo("config/gamedata/units.toml");
    if !units.exists() {
        eprintln!(
            "skipping: {} is not present (generated data, D8)",
            units.display()
        );
        return;
    }
    let pack = ContentPack::load(&repo("config")).expect("the pack");
    let scenario =
        load_scenario_file(&repo("config/acceptance.toml")).expect("the acceptance scenario");
    let civs = load_civs_file(&repo("config/gamedata/civs.toml")).expect("civs.toml");

    let (mut world1, mut runner1) = seeded_world(&pack, &civs, &scenario);
    run_ticks(&mut world1, &mut runner1, 600);

    // The save: bare engine bytes inside the envelope, beside the runner's
    // checkpoint. The bare bytes on their own must decode runnerless.
    let bare_bytes = world1.state(&pack).expect("the world writes itself down");
    assert!(
        SavedSession::decode(&bare_bytes)
            .expect("bare world bytes decode")
            .runner
            .is_none(),
        "a bare --state-out file is a runnerless session, never a saved match"
    );
    let session = SavedSession {
        version: SAVED_SESSION_VERSION,
        tick: world1.tick(),
        world: bare_bytes,
        runner: Some(runner1.checkpoint()),
        bare: false,
    };
    let bytes = session.encode().expect("the session encodes");
    let decoded = SavedSession::decode(&bytes).expect("the session decodes");

    let mut world2 = World::from_state(&pack, &decoded.world).expect("the saved world loads");
    assert_eq!(
        world2.tick(),
        decoded.tick,
        "the loaded world is at the tick the envelope names"
    );
    let mut runner2 = Runner::new(&scenario, world2.tick_rate_hz()).expect("a fresh runner");
    runner2
        .restore_checkpoint(decoded.runner.as_ref().expect("a saved runner"))
        .expect("the saved checkpoint belongs to this scenario");

    run_ticks(&mut world1, &mut runner1, 300);
    run_ticks(&mut world2, &mut runner2, 300);

    assert_eq!(
        world2.state_hash(),
        world1.state_hash(),
        "the restored match parted company with the uninterrupted one"
    );
    assert_eq!(
        runner2.checkpoint(),
        runner1.checkpoint(),
        "the restored runner's schedule parted company with the original's"
    );
}

/// **The steps half of the stood continuation.** The acceptance scenario
/// carries rules but no `[[step]]`s, so the test above cannot show a restored
/// runner refusing to re-fire a step it already ran. This one can: a train
/// step at 10s (due tick 200) and a stop at 40s (due tick 800, after the
/// split), saved at tick 600, both runners reaching tick 900 at `next == 2`.
///
/// Step 1 is chosen to be **non-idempotent if re-issued**: training spends
/// 50 food and queues a villager, so a fresh runner restored without its
/// checkpoint re-fires it at its first `due` after tick 600 and the worlds
/// part. Checkpoint equality alone cannot catch that re-fire - an outcome
/// is recorded under the step's own tick, so firing late writes the same
/// `(10.0, Ran)` entry - which is why the world hash, not the checkpoint,
/// is the load-bearing assert at the end. (A `stop` step would prove
/// nothing here: stopping an already-idle villager twice is the same world
/// either way, and every assertion would pass on a runner never restored.)
#[test]
fn a_restored_runner_does_not_refire_steps_it_already_ran() {
    let units = repo("config/gamedata/units.toml");
    if !units.exists() {
        eprintln!(
            "skipping: {} is not present (generated data, D8)",
            units.display()
        );
        return;
    }
    let pack = ContentPack::load(&repo("config")).expect("the pack");
    let civs = load_civs_file(&repo("config/gamedata/civs.toml")).expect("civs.toml");
    let scenario = load_scenario_str(
        r#"
schema = 2
duration_seconds = 60.0

[[step]]
at_seconds = 10.0
player = 1
kind = "train"
building = "town_center"
role = "villager"

[[step]]
at_seconds = 40.0
player = 1
kind = "stop"
villager = 1
"#,
        "<session-steps>",
    )
    .expect("the scenario parses");

    let (mut world1, mut runner1) = seeded_world(&pack, &civs, &scenario);
    run_ticks(&mut world1, &mut runner1, 600);
    let at_save = runner1.checkpoint();
    assert_eq!(
        at_save.next, 1,
        "the 10s step fired by tick 600, the 40s step has not"
    );
    assert_eq!(at_save.outcomes.len(), 1);
    assert_eq!(
        at_save.outcomes,
        vec![(10.0, Outcome::Ran)],
        "the train step actually trained: a refusal here would spend nothing, \
         and a re-fire below would be undetectable"
    );

    let session = SavedSession {
        version: SAVED_SESSION_VERSION,
        tick: world1.tick(),
        world: world1.state(&pack).expect("the world writes itself down"),
        runner: Some(runner1.checkpoint()),
        bare: false,
    };
    let decoded = SavedSession::decode(&session.encode().expect("the session encodes"))
        .expect("the session decodes");
    let mut world2 = World::from_state(&pack, &decoded.world).expect("the saved world loads");
    let mut runner2 = Runner::new(&scenario, world2.tick_rate_hz()).expect("a fresh runner");
    runner2
        .restore_checkpoint(decoded.runner.as_ref().expect("a saved runner"))
        .expect("the saved checkpoint belongs to this scenario");
    assert_eq!(
        runner2.checkpoint().next,
        1,
        "the restore lands mid-schedule"
    );

    run_ticks(&mut world1, &mut runner1, 300);
    run_ticks(&mut world2, &mut runner2, 300);

    let (done1, done2) = (runner1.checkpoint(), runner2.checkpoint());
    assert_eq!(done1.next, 2, "both steps fired by tick 900");
    assert_eq!(
        done2.next, 2,
        "the restored runner ran the 40s step exactly once"
    );
    assert_eq!(done2.outcomes, done1.outcomes, "no step fired twice");
    assert_eq!(done2, done1);
    // The load-bearing assert (see the doc above): a re-fired train spends
    // food and queues a second villager, which the checkpoint cannot see.
    assert_eq!(
        world2.state_hash(),
        world1.state_hash(),
        "the restored match parted company with the uninterrupted one"
    );
}
