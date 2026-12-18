//! Runner checkpoint: restore-then-checkpoint round-trips, and a checkpoint
//! that does not belong to this scenario (or does not fit it) is refused
//! without touching the runner.

use std::collections::BTreeMap;

use ruage_script::{Outcome, Runner, load_scenario_str};

/// Two `stop` steps and two rules: room for `next` 0..=2, rule keys 0..=1,
/// and a `fired_times` of length 2.
fn runner(stop_at: f64) -> Runner {
    runner_with(stop_at, 3.0, 60.0)
}

fn runner_with(stop_at: f64, wood_cooldown: f64, duration: f64) -> Runner {
    let text = format!(
        r#"
schema = 2
duration_seconds = {duration:.1}

[[step]]
at_seconds = {stop_at:.1}
player = 1
kind = "stop"
villager = 0

[[step]]
at_seconds = 2.0
player = 1
kind = "stop"
villager = 1

[[rule]]
player = 1
cooldown_seconds = 2.0
do = "gather"
resource = "food"

[[rule]]
player = 1
cooldown_seconds = {wood_cooldown:.1}
do = "gather"
resource = "wood"
"#
    );
    let scenario = load_scenario_str(&text, "<checkpoint>").expect("the scenario parses");
    Runner::new(&scenario, 20).expect("a runner")
}

/// Put a runner into a non-default valid state, so a refused restore that wrongly
/// assigns even one field early is observable against it.
fn seed(runner: &mut Runner) {
    let mut checkpoint = runner.checkpoint();
    checkpoint.next = 1;
    checkpoint.fired = BTreeMap::from([(0, 10)]);
    checkpoint.fired_times = vec![3, 2];
    checkpoint.rule_refusals = vec![(1.5, "no wood".to_owned())];
    checkpoint.outcomes = vec![(1.0, Outcome::Ran)];
    runner
        .restore_checkpoint(&checkpoint)
        .expect("the seeded state is valid for this runner");
}

#[test]
fn restore_then_checkpoint_round_trips_every_field() {
    let mut checkpoint = runner(1.0).checkpoint();
    checkpoint.next = 2;
    checkpoint.fired = BTreeMap::from([(0, 10), (1, 30)]);
    checkpoint.fired_times = vec![3, 2];
    checkpoint.rule_refusals = vec![(1.5, "no wood".to_owned())];
    checkpoint.outcomes = vec![
        (1.0, Outcome::Ran),
        (2.0, Outcome::Refused("no villager".to_owned())),
    ];

    let mut restored = runner(1.0);
    restored
        .restore_checkpoint(&checkpoint)
        .expect("a checkpoint from the same scenario restores");

    assert_eq!(restored.checkpoint(), checkpoint);
}

#[test]
fn a_fingerprint_mismatch_is_refused_and_leaves_the_runner_unchanged() {
    let checkpoint = runner(1.0).checkpoint();
    let mut other = runner(5.0);
    seed(&mut other);
    let before = other.checkpoint();
    assert_ne!(
        checkpoint.scenario_fingerprint, before.scenario_fingerprint,
        "a scenario differing in one step tick must fingerprint differently"
    );

    let err = other
        .restore_checkpoint(&checkpoint)
        .expect_err("a checkpoint from a different scenario must be refused");

    assert!(
        err.contains(&checkpoint.scenario_fingerprint.to_string()),
        "the refusal names the checkpoint fingerprint {checkpoint:?}: {err}"
    );
    assert!(
        err.contains(&before.scenario_fingerprint.to_string()),
        "the refusal names this runner's fingerprint {before:?}: {err}"
    );
    assert_eq!(
        other.checkpoint(),
        before,
        "a refused restore changes nothing"
    );
}

#[test]
fn an_out_of_range_next_is_refused_and_leaves_the_runner_unchanged() {
    let mut checkpoint = runner(1.0).checkpoint();
    checkpoint.next = 3;
    // Keep the outcomes count consistent, so only the `next` bound can refuse it.
    checkpoint.outcomes = vec![
        (1.0, Outcome::Ran),
        (2.0, Outcome::Ran),
        (3.0, Outcome::Ran),
    ];

    let mut restored = runner(1.0);
    seed(&mut restored);
    let before = restored.checkpoint();
    assert!(
        restored.restore_checkpoint(&checkpoint).is_err(),
        "next past the last step must be refused"
    );
    assert_eq!(restored.checkpoint(), before);
}

#[test]
fn an_out_of_range_fired_key_is_refused_and_leaves_the_runner_unchanged() {
    let mut checkpoint = runner(1.0).checkpoint();
    checkpoint.fired = BTreeMap::from([(2, 0)]);

    let mut restored = runner(1.0);
    seed(&mut restored);
    let before = restored.checkpoint();
    assert!(
        restored.restore_checkpoint(&checkpoint).is_err(),
        "a fired key past the last rule must be refused"
    );
    assert_eq!(restored.checkpoint(), before);
}

#[test]
fn a_wrong_length_fired_times_is_refused_and_leaves_the_runner_unchanged() {
    let mut checkpoint = runner(1.0).checkpoint();
    checkpoint.fired_times = vec![0];

    let mut restored = runner(1.0);
    seed(&mut restored);
    let before = restored.checkpoint();
    assert!(
        restored.restore_checkpoint(&checkpoint).is_err(),
        "fired_times must have one entry per rule"
    );
    assert_eq!(restored.checkpoint(), before);
}

#[test]
fn a_rule_edit_changes_the_fingerprint() {
    let checkpoint = runner(1.0).checkpoint();
    let mut other = runner_with(1.0, 4.0, 60.0);
    assert_ne!(
        checkpoint.scenario_fingerprint,
        other.checkpoint().scenario_fingerprint,
        "a rule cooldown edit must fingerprint differently"
    );
    assert!(
        other.restore_checkpoint(&checkpoint).is_err(),
        "a checkpoint from edited rules must be refused"
    );
}

#[test]
fn a_duration_edit_changes_the_fingerprint() {
    let checkpoint = runner(1.0).checkpoint();
    let other = runner_with(1.0, 3.0, 61.0);
    assert_ne!(
        checkpoint.scenario_fingerprint,
        other.checkpoint().scenario_fingerprint,
        "a duration edit must fingerprint differently"
    );
}

#[test]
fn next_at_the_last_step_is_accepted() {
    let mut checkpoint = runner(1.0).checkpoint();
    checkpoint.next = 2;
    checkpoint.outcomes = vec![(1.0, Outcome::Ran), (2.0, Outcome::Ran)];

    let mut restored = runner(1.0);
    restored
        .restore_checkpoint(&checkpoint)
        .expect("next == steps.len() is the finished boundary, not past it");
    assert_eq!(restored.checkpoint().next, 2);
}

#[test]
fn an_outcomes_count_that_disagrees_with_next_is_refused_and_leaves_the_runner_unchanged() {
    let mut checkpoint = runner(1.0).checkpoint();
    checkpoint.next = 2;

    let mut restored = runner(1.0);
    seed(&mut restored);
    let before = restored.checkpoint();
    assert!(
        restored.restore_checkpoint(&checkpoint).is_err(),
        "outcomes must number exactly the steps run"
    );
    assert_eq!(restored.checkpoint(), before);
}

#[test]
fn a_scenario_without_rules_accepts_an_empty_checkpoint() {
    let text = r#"
schema = 2
duration_seconds = 60.0
"#;
    let scenario = load_scenario_str(text, "<checkpoint>").expect("the scenario parses");
    let checkpoint = Runner::new(&scenario, 20).expect("a runner").checkpoint();

    let mut restored = Runner::new(&scenario, 20).expect("a runner");
    restored
        .restore_checkpoint(&checkpoint)
        .expect("no rules: empty fired and fired_times are the valid state");
}

/// Sub-tick timings resolve to the same ticks at 20 Hz and 21 Hz (0.04 s rounds to
/// tick 1 at both), so only the rate itself can tell the fingerprints apart: a
/// checkpoint taken at one rate must refuse to restore at the other.
#[test]
fn a_tick_rate_change_changes_the_fingerprint() {
    let text = r#"
schema = 2
duration_seconds = 0.04

[[step]]
at_seconds = 0.04
player = 1
kind = "stop"
villager = 0

[[rule]]
player = 1
cooldown_seconds = 0.04
do = "gather"
resource = "food"
"#;
    let scenario = load_scenario_str(text, "<checkpoint>").expect("the scenario parses");
    let at_20 = Runner::new(&scenario, 20).expect("a runner");
    let mut at_21 = Runner::new(&scenario, 21).expect("a runner");

    assert_ne!(
        at_20.checkpoint().scenario_fingerprint,
        at_21.checkpoint().scenario_fingerprint,
        "the same scenario at two tick rates must fingerprint differently"
    );
    assert!(
        at_21.restore_checkpoint(&at_20.checkpoint()).is_err(),
        "a checkpoint from another tick rate must be refused"
    );
}

#[test]
fn a_fired_times_count_no_live_runner_can_reach_is_refused_and_leaves_the_runner_unchanged() {
    let mut checkpoint = runner(1.0).checkpoint();
    checkpoint.fired_times = vec![usize::MAX, 2];

    let mut restored = runner(1.0);
    seed(&mut restored);
    let before = restored.checkpoint();
    assert!(
        restored.restore_checkpoint(&checkpoint).is_err(),
        "usize::MAX firings is not a state a live runner produced"
    );
    assert_eq!(restored.checkpoint(), before);
}
