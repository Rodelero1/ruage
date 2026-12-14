# 2026-12-14 — pause-timer freeze (seed 7 tick 1646→1650): pause ticks on zero delta, underfoot waypoint spends

## What changed
- `crates/sim/src/world/motion.rs` (`move_bodies`): paused check moved before the zero-delta `Idle` arm; `Idle` now fires only with no waypoint left, otherwise falls through to `walk_the_step` (gap-0 spend + `speed / tick_rate` budget).
- RED pins in-crate (`world::motion::pause_freeze_tests`, 2/2): paused zero-delta ticks 2→1 as `Paused`; underfoot waypoint spends on zero delta.
- ADR `docs/adr/0032-pause-timer-ticks-on-zero-delta.md` drafted (awaiting sign).
- Deleted untracked `crates/sim/examples/probe1600.rs` before landing.

## Evidence
- RED watched failing: both pins FAILED on the pre-fix tree (pause stuck at 2; waypoint never spent), GREEN after.
- End-to-end A/B, headless seed 7 acceptance: pre-fix `dump4000.csv` id 4 frozen `Return>EntityId(1)` carry 10.00 at (13.96,18.38) path 1; post-fix `dump4000-fix.csv` id 4 deposited and re-gathering (`Gather@EntityId(106)`, carry 0.00) at (13.80,21.63) path 1. Tick-1700 post-fix still shows id 4 mid-Return (expected: jam clears between 1700–4000).
- `cargo test -p ruage-sim --lib`: 17/17 pass (incl. 2 new). Targeted integration (`head_on`, `moving_bodies`, `no_jump`, `replan` spot checks): green.
- `cargo clippy --offline --all-targets -- -D warnings`: clean. `cargo fmt --check`: clean (after `probe1600.rs` removal).

## Performance
- `cargo test -p ruage-sim --lib`: 0.6–0.7 s (noise-level vs pre-fix).
- Headless seed-7 runs: tick 1700 and tick 4000 each complete in normal wall time (no per-tick search added — the fix removes a bypass, adds one `next_waypoint` lookup on zero-delta ticks only).
- No new searches, no new allocations on the hot path: one `BTreeMap::get` for the waypoint check on zero-delta ticks; paused ticks do one `saturating_sub` + record.

## Stability
- Attacked: zero delta with no waypoint still `Idle` (preserved, `stalled` cleared); paused with route keeps route untouched (no spend while paused); unpaused underfoot spends exactly the underfoot point then walks the budget (no double-spend — `spend_waypoint` removes one point); non-unit deltas unaffected (projectile `by_task` path unchanged).
- `make ai-review`: unavailable in this box (no LLM endpoint configured) — no findings to fold in; the diff is 12 lines of ordering + 100 lines of in-crate tests.
- Full workspace `cargo test --offline`: all green (30 binaries, 0 failed, 2 ignored) — the 5 pre-existing reds named at `968b5bc` no longer reproduce with this fix.

## Follow-ups
- Owner sign on ADR 0032 → flip DRAFT to SIGNED, no MANIFEST/bank changes (narrowing).
- `make decision-index`, `make review-index` after sign.
