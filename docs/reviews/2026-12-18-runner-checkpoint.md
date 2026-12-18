# Review — runner checkpoint (`RunnerCheckpoint`) (2026-12-18)

Slice 2 of the owner-approved permanent inspect aids + session save (compact in
`docs/next-step.md`, top block). Build-review-loop: build `general`/
`opencode-go/muse-ember-1.1` (`rust-best-practices`+`tdd`), review `review`/
`opencode-go/deepseek-v4.1-flash` (`rust-review`), agreement round 1. Files:
`crates/script/src/lib.rs`, new `crates/script/tests/checkpoint.rs`.

## What landed

- `RunnerCheckpoint{scenario_fingerprint, next, fired, fired_times,
  rule_refusals, outcomes}` (public fields documented), `Serialize`/`Deserialize`
  derives on it and on `Outcome`. `checkpoint()` deep-clones runner state.
- `scenario_fingerprint` computed once in `Runner::new` over the *resolved*
  scenario (schema, duration, sorted steps' tick/player/kind, rules'
  at/cooldown/body, counts and Debug texts length-prefixed). It exists because
  `acceptance.toml` is not in the pack hash: an edited scenario must refuse a
  checkpoint rather than reinterpret `next`/`fired` against different steps.
- `restore_checkpoint` validates fingerprint, `next` bounds, the
  `outcomes.len() == next` invariant `due_steps` maintains, `fired_times`
  length, and `fired` key range — all before any assignment, so a refusal
  leaves the runner exactly as it was. Every refusal names both sides.

RED was watched via a stub (defaults returning checkpoint, `Ok(())` restore):
round-trip failed on every field, fingerprint test failed 0 vs 0. Reviewer
mutation-verified in a scratch worktree: removing step mixing turns the mismatch
test red; removing rule mixing did **not** (no rule-edit test existed) — accepted
and fixed at landing (below).

Review lows, all accepted and fixed at landing: rule-edit and duration-edit
fingerprint tests added; refusal tests now seed the target runner with non-default
valid state first, so a premature field assignment is observable (reviewer's
mutation kept the old tests green — the new seeding catches it); boundary pins
added (`next == steps.len()` accepted, empty-rules checkpoint accepted);
`SCENARIO_SCHEMA` mixed into the fingerprint and Debug texts length-prefixed;
outcomes/next count validated; per-field docs added.

## Performance

- Fingerprint is computed once per `Runner::new` over steps+rules and compared
  once per restore; nothing runs per tick. `due_steps`/`due_rules` untouched.
- `cargo test -p ruage-script --offline`: **10 passed / 0 failed** (checkpoint bin
  finished in 0.00 s). `cargo clippy -p ruage-script --offline --all-targets --
  -D warnings` clean; `cargo fmt --check` clean. No sim lines changed: no hash
  or probe number is owed.

## Stability

Attacked: fingerprint excludes nothing the executor reads (reviewer traced
`due_steps`/`due_rules` field use; stable sort keeps equal `(tick, player)` steps
deterministic; no hash containers in `Rule`/`StepKind` shapes, so Debug order is
run-independent; floats are validated finite before hashing). Restore ordering
validated-then-assign verified by reading, and now by test seeding. Known
accepted edges, failing safe (refusal, never divergence): `-0.0` vs `0.0` rule
seconds fingerprint differently though they resolve alike; a future `Debug`
format change invalidates old fingerprints.

Deferred, explicitly: the stood continuation pin (advance → checkpoint → restore
→ continue, same Hash) has no seam inside `ruage-script` (no tests dir existed;
seeded-world helpers live in sim test binaries). It lands with slice 3's session
fixture, which can seed a real world — before Save/Load ships, per review.

OCR disposition: in-loop workspace OCR waived by evidence (known untracked
`AoE2DE/` traversal timeout; `ocr_health` OK, preview only). Commit-scope OCR over
`61a4e59` completed with 2 medium findings, both verified and fixed at landing:
**(medium)** `tick_rate_hz` was missing from the fingerprint, so sub-tick timings
rounding identically at two rates shared one — the rate is now mixed in, pinned by
a 20 Hz vs 21 Hz test whose resolved ticks coincide; **(medium)** a checkpoint
with `fired_times` at `usize::MAX` was accepted and would overflow on the next
firing — restore now refuses the ceiling value and `due_rules` saturates its
increment regardless. A `fired` tick in the far future was adjudicated accepted:
it only suppresses its rule via `saturating_sub` (no panic path), and save files
are the player's own local files. Script suite after the fixes: 20 passed
(12 checkpoint + 8 session) / 0 failed. A second commit-scope OCR pass over the
fix commit completed clean: **0 findings**.
Own errors: the first test draft let the reviewer's two mutations stay green
(rule mixing deletable, premature assignment invisible) — both were test-design
faults in the build spec's minimum pins, now seeded/edited so they cannot recur
silently.
