# Review — session save/load (`SavedSession`, window Save/Load) (2026-12-18)

Slice 3 of the owner-approved permanent inspect aids + session save (compact in
`docs/next-step.md`, top block). Build-review-loop: build `general`/
`opencode-go/muse-ember-1.1` (`rust-best-practices`+`tdd`), review `review`/
`opencode-go/deepseek-v4.1-flash` (`rust-review`), agreement round 3 (rounds 1–2
NOT AGREEMENT on envelope fallback, pack drift, and two vacuous test pins — all
mutation-verified by the reviewer in scratch). Files: `crates/script/src/lib.rs`
(+`Cargo.toml`/`Cargo.lock` rmp-serde), `crates/script/tests/session.rs` (new),
`crates/view/src/lib.rs`, `ui.rs`, `bin/window.rs`, `tests/hud.rs`,
`unit_ids.rs`, new `tests/session_pack.rs`, `.gitignore`.

## What landed

- `SavedSession` envelope in `ruage-script`: `RUAGES1\0` magic + named-field
  MessagePack `{version: 1, tick, world: World::state bytes, runner:
  Option<RunnerCheckpoint>}`. Magic-headed bytes decode strictly — corrupt or
  future-reshaped envelopes refuse as corrupt, other versions refuse by name, no
  fallback to bare. Non-magic bytes decode as a runnerless bare `--state-out`
  session for headless repro (slice 4); a bare `World::state` map cannot
  false-decode as an envelope (no `version`/`world`/`runner` fields).
- Window: Escape menu is now Resume/Save/Load/Unit-Ids/Restart/Quit (keys
  `S`/`L`/`I`/`R`/`Q` in menu, `S` quicksave outside it, Load deliberately
  menu-only since it replaces the match). One slot `saves/save.state`, written
  via tmp+rename after a read-back hash verification, auto-pausing on success.
  Save and load both refuse when the content pack drifted from launch
  (`session_pack_refusal`, pure + tested) or carries active overrides the
  window never loaded. Load is transactional — decode, pack, `from_state`,
  envelope-tick cross-check and runner restore all complete before any `App`
  field changes; on success it lands paused with selection/card/order/placement
  cleared and camera/pace/ids setting kept. Every refusal names its path;
  save refusals also log to stderr. `saves/` is gitignored (unanchored, so the
  bin test's package-dir slot is covered too).

## Performance

- `cargo test -p ruage-view -p ruage-script --offline`: **165 passed / 0 failed /
  2 ignored** (orchestrator re-run; bin test 6.69 s debug incl. seeded match
  stepping, session suite ~2 s). Continuation pins: acceptance scenario
  600 ticks → save → restore → 300 ticks, hash and checkpoint equal; synthetic
  Train/Stop steps across the split likewise. Clippy `-D warnings` and fmt
  clean on both crates. Sim untouched: no hash/probe movement owed. The save's
  own wall cost (one `state` write + read-back verify + rename) is unmeasured
  live — `DISPLAY` is unset on this box, so the GUI path is compile- and
  bin-test-verified only; first owner run is the measurement.

## Stability

Attacked across three rounds, each by mutation in scratch: truncated and
renamed-field envelopes fell back to bare (round 1) → magic header, now refused
as corrupt at wire level, fixture renames the actual `0xa5"world"` key;
pack edited after launch was silently stamped (round 1) → launch identity
captured at startup, drift refused by name before any state stamping;
fresh-runner restore passed the first steps test because `Stop` is idempotent
(round 2) → Train step, world hash now diverges under the mutation with the
exact hashes recorded in the round-3 review; skipping restore in `load_now`
passed the bin test (round 2) → checkpoint equality assert, mutation-red;
partial-magic prefixes, `(launch None, error None)` fail-open, load refusals
without paths, and panic-unsafe test cleanup all fixed at landing and pinned.
Known accepted limits: a future reshaped envelope reports "corrupt … missing
field" rather than its version number (refused either way); `Restart` after a
load restarts the launch seed (the session carries no seed).

OCR disposition: in-loop workspace OCR waived by evidence (known untracked
`AoE2DE/` traversal timeout; `ocr_health` OK, preview only each round).
Commit-scope OCR over `1d46655` completed with 6 findings, all verified and
fixed in a follow-up commit: **(medium)** the envelope magic's embedded version
could be bumped apart from `SAVED_SESSION_VERSION`, routing future envelopes to
the bare branch — the magic is now documented as a fixed family tag that must
never be bumped with the version; **(medium)** the bin test swept the
*production* slot path under `crates/view/saves/` — the slot is now an `App`
field and the test redirects it to a temp directory it owns; **(low)** the world
bytes rode MessagePack's array encoding (~1.5× inflation) — now `serde_bytes`
bin encoding (wire change, same-day feature, no released saves); **(low)** a
failed write/rename left the tmp file — both error paths sweep it; **(low)** the
pre-commit hook did not refuse `saves/` paths — `(^|/)saves/` added beside the
data extensions; **(low)** path assertions assumed `/` separators — they now
compare against the slot path's own rendering. Suites after the fixes:
view+script+harness 182 passed / 0 failed / 2 ignored. Second OCR pass over
that fix commit found 4 further lows (hook matching the slot filename anywhere,
tmp name derived by replacing the slot's extension, sweep assert ordered after
its deletions, bin encoding unpinned) — all fixed; third pass over the second
fix commit: **0 findings**.
Own errors: the first build spec's decode design (typed-decode-or-bare) and its
"editing the pack must refuse" comment both asserted invariants the code did
not enforce — the reviewer's scratch mutations were the evidence; the vacuous
Stop-step pin was my spec's fixture choice, caught only when the reviewer ran
the mutation I should have required in round 1.
