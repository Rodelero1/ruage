# Review — headless `--state-in` (2026-12-18)

Slice 4 (final) of the owner-approved permanent inspect aids + session save
(compact in `docs/next-step.md`, top block). Build-review-loop: build `general`/
`opencode-go/muse-ember-1.1` (`rust-best-practices`+`tdd`), review `review`/
`opencode-go/deepseek-v4.1-flash` (`rust-review`), agreement round 1. Files:
`crates/harness/src/bin/ruage-headless.rs`, `crates/harness/tests/headless.rs`.

## What landed

- `--state-in <state>` (KNOWN 17→18, USAGE updated): branches before any seeding
  input is required, so the mode needs only `--config` (pack dir = its parent),
  the state file and `--ticks`; seeding flags are documented as ignored there.
  Both modes hand one `(world, runner, ticks)` into the single existing tail
  (due-before-step loop, `--report`, bare `--state-out`, `--dump`, final
  hash/repaths/plans line), so normal-mode output is byte-identical.
- Envelope + `--script`: runner restored (fingerprint refusals surface verbatim).
  Envelope without `--script`: stderr note says it is stepping the world only and
  scripted orders due after the save will not fire. Bare + `--script`: refused
  (no runner checkpoint to resume). Bare alone: world-only stepping. `--ticks`
  is always required in this mode and its refusal names the loaded tick.
  Read/decode/load errors name the state path; an envelope whose tick disagrees
  with its world tick refuses as corrupt.

RED was real: all 6 new tests failed `--state-in is not a known flag` against the
pre-feature binary. Reviewer mutations in scratch: skipping `restore_checkpoint`
in `load_saved_world` fails the envelope-continuation CLI test at the hash;
Allowing bare+`--script` through fails its refusal test.

Review lows taken at landing: usage documents the minimal flag set;
`from_state` errors and the new envelope-tick cross-check name the state file;
the world-only note is asserted on stderr specifically; `full_seeded_args`
passes `--overrides` when the pack has one so the split-run halves cannot
diverge when overrides gain entries. Accepted as recorded follow-up: test temp
files under `/tmp` are cleaned at test end only (no Drop guard) — debris stays
in `/tmp`, never in the repo.

## Performance

- Manual split pair (builder-measured, reviewer gate-identical): seeded 10 ticks
  `--state-out` `bytes=52150 write_us=2564 read_us=11471`; `--state-in` +10 and
  the straight 20-tick run both print `tick=20 ... hash=9515ec2329fc439d
  repaths=0 plans=0`.
- `cargo test -p ruage-harness --offline`: **15 passed / 0 failed** (9
  pre-existing + 6 new; orchestrator re-run 9.07 s). Clippy `-D warnings` and
  fmt clean (pre-existing `[lints]` manifest warnings are not code failures).

## Stability

Attacked: normal-mode equivalence traced line-by-line by review (load order,
error strings, ticks-from-script fallback, tail reporting all unchanged;
`the_same_invocation_twice_gives_byte_identical_output` still green);
T1's full-tables asymmetry named and documented in the test (a lightly seeded
straight run is a different world than `from_state`'s pack-loaded one — the
fix is in the fixture, not the binary); T2 envelope continuation is
load-bearing under mutation; T6's fingerprint refusal proven to come from
`restore_checkpoint`, not tree parsing. Known limit, by design: world-only
stepping of an envelope (no `--script`) diverges from a live window session
exactly where scripted orders come due — the runner checkpoint is carried in
the file but only restored when a matching `--script` is named, and the mode
says so on stderr.

OCR disposition: in-loop workspace OCR waived by evidence (known untracked
`AoE2DE/` traversal timeout; `ocr_health` OK, preview only). Commit-scope OCR over
`f264a0b` completed with 4 findings, all verified and fixed in a follow-up commit:
**(medium)** the usage note inaccurately claimed only `--config`/`--state-in`/
`--ticks` are read (this slice's own landing edit) — `--script`, `--report`,
`--dump`, `--state-out` still apply, and the text now says so;
**(medium)** seeding table flags (`--combat`, `--overrides`, …) were accepted
and silently ignored — they now refuse by name in `--state-in` mode, matching
this runner's no-silent-difference rule, pinned by test; **(low)** the
checkpoint-restore error lacked the `state {path}:` prefix its siblings carry —
prefixed; **(low)** the envelope-tick check keyed on `runner.is_some()`, letting
a runnerless envelope skip it — `SavedSession` now records the decoded form
(`bare`, unserialised) and the check keys on that. Suites after the fixes:
view+script+harness 182 passed / 0 failed / 2 ignored. Second OCR pass over the
fix commit completed clean: **0 findings**.
Own errors: none new on this slice beyond the lows taken above; the T1
full-tables divergence was the builder's catch, correctly fixed test-side.
