# ADR 0032: the pause timer ticks on a zero delta, and an underfoot waypoint spends (DRAFT)

- **Status:** Draft 2026-12-14. No bank deletion owed (narrowing, not a migration).

## Context

Owner manual repro 2026-12-14 (`git pull; make build; make run`, window `config --seed 7`, no orders): at ~tick 1640 one villager with 10 food walking to the town centre meets another with empty hands returning from it head-on; neither repaths, both frozen. Probe `crates/sim/examples/probe1600.rs` (untracked, since deleted) pins the pair: tick 1646 both `WaitBlocked` with id 4 `pause=2`, 1647–1648 `Paused`, 1649 second `WaitBlocked` re-arms `pause=2`, 1650+ `Idle` with `pause=2` frozen and `path=1`. Starters are `born 0`; the id tie-break works (1646/1649 older id 2 walks, younger id 4 pauses) — the same-age staggered-birth hypothesis is refuted.

Two arms combine into the freeze. `move_bodies` ran the zero-delta `Idle` arm before the paused check, so a paused body whose task layer hands `(0,0)` was recorded `Idle`, had `stalled` cleared, and never ticked its pause down. And `motion_of` returns `(0,0)` on an underfoot waypoint (`step_towards` gap-0 zero), so the `walk_the_step` gap-0 spend arm was unreachable and the route sat at `path=1` forever.

## Decision

Pause is a timer, not gated on delta. The paused check runs first in `move_bodies`: a paused body ticks down and stands as `Paused` whatever delta it was handed, keeping its route.

A zero delta with route left still walks. The `Idle` arm fires only when no waypoint remains; otherwise the pass falls through to `walk_the_step`, which spends the underfoot waypoint (gap-0 arm) and walks the tick's `speed / tick_rate` budget along the route. The delta stays a direction; the length stays the rule.

What does not change: a paused body keeps its route untouched; a body with no waypoint left still stands as `Idle`; `stalled` still clears on `Idle` and still counts on a refused wait; the DE ally/other drawn band and the twenty-refusal off-grid fallback are untouched. Universal across tasks — no per-task or per-drop exceptions.

## Considered options

Keep the zero-delta bypass first and tick pause inside it: rejected — it splits the timer across two arms, and the next refactor reintroduces the freeze by touching only one.

Spend the underfoot waypoint in `motion_of` instead of the pass: rejected — `motion_of` is a measurement (which delta the task wants now), and spending belongs to the pass that owns the route; teaching the ruler to move the body hides the write.

Replan on `Idle` to clear the jam: rejected — the route is correct and the pause is owed; a replan treats a timer as a plan and pays a search per stuck tick.

## Consequences

A head-on with an underfoot waypoint pauses the higher id for the drawn band and resumes it: the timer runs out even while the handed delta is zero, and the route advances underfoot instead of sitting at `path=1`. `Idle` again means no waypoint and no pause, not a frozen timer.

## Sign-off checklist (agreement on shape — gates signature)

- [ ] Decision states the rule in full sentences: pause ticks on any delta, underfoot spends, Idle only with no waypoint, universal across tasks
- [ ] Rejected options named with reason (split timer, spend in measurement, replan on Idle)
- [ ] Consequences named (pause drains, route advances, Idle is honest)
- [ ] Owner verdict: sign
- [ ] On sign: no MANIFEST row and no bank deletion (narrowing, no D-id maps), live files regen where touched

## Landing checklist (proof — runs per slice via build-review-loop, gates landing not signature)

- [x] RED fixture watched failing (paused zero-delta keeps pause at 2; underfoot waypoint never spends)
- [x] GREEN behind the same fixture (`world::motion::pause_freeze_tests`, 2/2)
- [ ] Full suite green with pre-existing reds only, named
- [ ] `cargo clippy --offline --all-targets -- -D warnings` clean, `cargo fmt --check` clean
- [ ] Review note with `## Performance` + `## Stability` (`docs/reviews/<date>-<topic>.md`), `make decision-index`, `make review-index`

## Status 2026-12-14, draft

Awaiting owner sign-off. Implementation (test + fix) already GREEN behind the RED pins above; landing follows sign-off.
