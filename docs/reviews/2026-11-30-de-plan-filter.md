# 2026-11-30 — DE plan filter: `moved`-alone plus `born` guard (row 1, option b)

*Owner order 2026-11-30: pathfinding follows DE; eliminate the register differences. Code + docs; no AI/mod work.*

## What was done

- **Filter port** (`crates/sim/src/lib.rs:1983-2004`): `standing_bodies` dropped the `has_route` half. A stander box is
  now dropped when the body **moved on the previous tick and has moved since it appeared** (`moved && !just_placed`)
  — movement alone, no route half, matching HD's `(not on own list) AND (not moving)` and DE's remove-the-mesh-rect-
  while-moving. Touch rule untouched (the `<=`-vs-`<` bounds row owns it).
- **`Entity.born: u64`** (`lib.rs:190`): the spawn tick, written once at insertion, never after. All 8 constructors
  (`lib.rs`, `seed.rs` ×4, `orders.rs`, `train.rs`, `battle.rs`) init it from the existing `born` local. Without it a
  fresh spawn reads as moving on its landing tick and goes transparent for one tick; with it a spawn keeps its box
  exactly like DE's zero-velocity. `born` is spawn metadata, not motion state, so it stays out of `state_hash`
  (same reasoning as `last_step`, `variant`).
- **Tests** (`crates/sim/tests/moving_bodies.rs`, written first, watched fail):
  - `a_body_that_moved_without_a_route_is_not_planned_round` — RED before (bent `[(238000,222000),(238000,238000)]`
    off a column of 230000), GREEN after. Pins the one state where old and DE differ.
  - `a_just_placed_body_is_planned_round` — guard, green before and after. Pins the spawn against transparency.
  - `a_standing_body_with_a_route_is_planned_round` (existing) — still green: idle-with-route stays an obstacle.
- **Register**: deleted the plan's-body-test row (filter ported here; the tile-touch half is the bounds row's
  `<=`-vs-`<`); narrowed the obstacle-filter row to its remainder, the caller mate list (`FUN_007fe010`, unscheduled).
- **Stale prose corrected**: the register's "centre test" description died with the tile engine — the solver has
  forbidden grown-box interiors since New Way. The crosscheck note records the verification.

## Performance

- Targeted pins green: `moving_bodies` 3/3, `planning_round_bodies` 1/1, `contact_needs_one_collision` 1/1,
  `collision` 4/4, `geometry_*` 23/23 across 6 binaries. `fmt --check` clean, `clippy --all-targets -D warnings` clean.
- Full suite (`cargo test --offline --no-fail-fast`, whole workspace): **944 passed / 2 failed / 23 ignored**.
  The 2 reds are the known pre-existing `modifiers` Town-Watch failures
  (`town_patrol_stacks_its_four_tiles_on_town_watches`,
  `town_watch_widens_a_building_s_sight_and_leaves_its_range_alone`) — identical to the pre-slice baseline
  (942/2/23), so this slice adds its 2 new tests green and breaks nothing.
- Acceptance A/B, two-wave 11-man crowd, 800 ticks, deterministic seed 7 (temporary probe, deleted before commit):
  - BASE (`has_route && moved`): repaths=92, overlap pair-ticks=14332, `state_hash=518bd3c151001198`.
  - NEW (`moved && !just_placed`): repaths=142 (+54%), overlap pair-ticks=11719 (−18%), `state_hash=bda5789610ba2d2b`.
  - Reading: plans now go through movers (DE-like) and the step separates them via collision + re-plan — more repaths
    is the mechanism working, and the pile is smaller for it. +50 repaths over 800 pile-up ticks is modest against the
    D357 precedent (separation ×8). Closest pair 0 in both trees: exact co-location persists — that is arrival seating,
    the crowd-separation DEFECT row, explicitly not this slice.

## Stability

- Attacked the port for the D349 regression (dropping the route half once made every crowd unplannable): the failure
  then was *standing* bodies losing their boxes; the guard here keeps every never-moved and every idle body an
  obstacle — only bodies that actually stepped lose the box. The existing standing-with-route pin proves it.
- Attacked the spawn window: a spawn's landing tick reads `moved` by the tick clock; `born` closes exactly that tick
  and no other (`last_moved == born` can never recur once the body steps). Guard test pins it.
- Attacked the stop-transient (disclosed, not hidden): a body that *just* stopped reads as moving for one extra tick
  because plans compute before the movement pass — at plan time this tick's motion is unknowable. Cost if wrong: one
  tick per stop where a plan may route through a body that stays put; the step's collision test still refuses entry,
  so the failure mode is a wasted re-plan, never walking through a wall. No filter expression removes it in a
  discrete tick model; DE itself pays nothing here only because its mesh updates synchronously with motion.
- My errors this run: the first RED-test attempt asserted DE-straight-through on an arrival-idle body — invalid, DE
  bends there too (idle keeps the rect); reverted, file clean. A stash dance to get the BASE A/B number invalidated a
  background full-suite run — killed it rather than trust it, re-ran fresh. The temp A/B file initially failed on a
  one-player map fixture (both players need a town centre) and a `chain` style lint — fixed, measured, deleted.
- `born` never written after insertion: verified by grep — the only writes to `last_moved` are the two movement-pass
  sites (`step.rs:54`, `motion.rs:167`); no site touches `born` after construction.
