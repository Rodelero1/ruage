# Review — farm settle slide (2026-12-19)

Build round of the build-review-loop for villager 152's one-step slide on
his first whole-food grant at a farm spot (compact at the top of
`docs/next-step.md`; preserved incident copy
`/tmp/opencode/farm-jump-v152.state`, `saves/save.state` read-only). Build
`general`/`opencode-go/muse-ember-1.1` (`rust-best-practices`+`tdd`). Review
round (`review`, `rust-review`): **AGREEMENT** — zero blocking/major
findings; OCR (`ocr_review` workspace, exclude `AoE2DE/**`) completed with
0 findings on `crates/sim/src/world/step.rs` (session `7a97dc47…`; the test
file and docs are excluded by OCR's own rules and were covered by the
reviewer's manual audit). Reviewer nits are folded in below at landing.
Files: `crates/sim/src/world/step.rs`,
`crates/sim/tests/farm.rs`, `docs/next-step.md` (compact).

## What landed (build)

Scope A (owner-confirmed, farm-only, decide-side): when a farmer is settled
at his spot — `taking_at`, or the settled-outside stand arm — and his route
still has points, `decide` pushes his id to `work.drop_routes`, applied
after the movement pass (`step.rs:46-48`, existing mechanism). One shared
predicate (`drop_spot_tail`, computed beside `taking_at`) gates both arms,
and the points-exist check means a settled man asks once, not per tick.
Untouched, by owner decision: generic gatherers (lumberjack/miner tails),
the settled tolerance (radius, not equality), `FARM_SPOT_FOOD`, spot
points, `take_amount`, and the `motion.rs` zero-delta guard.

Why the ordering works: takes are granted before `move_bodies`, and the
guard stands a taking man only while `progress > 0`. On the settle tick the
kept fraction is the tick's rate — a walker carries no progress — so the
guard stands him that tick, the drop lands right after, and no route tail
remains for a later grant tick (kept fraction resets to 0 at the farm's
exact 0.4/s ÷ 20 Hz rate) to walk.

## TDD trail

RED first, watched failing against pre-fix code
(`a_settled_farmer_does_not_step_on_his_first_grant_at_a_spot`, single
farmer alone in the existing `cycle_scene` fixture; asserts position
constant from the settle tick until the spot advances, across the first
whole-food grant, and that the spot still advances after 2 food):

```
thread 'a_settled_farmer_does_not_step_on_his_first_grant_at_a_spot' panicked at crates/sim/tests/farm.rs:1403:13:
assertion `left == right` failed: the settled farmer moved at spot 0: settled at (Fixed(822649), Fixed(822648)) (tick 15), at tick 62 he stands at (Fixed(822500), Fixed(822500)) with carry 1 — one step toward his stance on the tick his kept progress reset
  left: (Fixed(822500), Fixed(822500))
 right: (Fixed(822649), Fixed(822648))
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 19 filtered out
```

GREEN after the wiring above: the new test passes; farm suite 20/20.

## Performance

- Probe A/B, same generated data both sides: `target/debug/ruage-headless
  --config config/sim.toml --state-in saves/save.state --ticks 20000`
  (debug build, wall clock, this box). Baseline (prebuilt old binary, 3
  runs): 101.9 s / 108.8 s / 97.1 s, **median 101.9 s**, hash
  `2b9f1f358bc568d7`, plans 26488. After (rebuilt, 3 runs): 83.1 s /
  80.1 s / 82.1 s, **median 82.1 s**, hash `979bb4df4c9386c1`, plans
  24102. Measured delta: **−19.8 s (−19%) median wall** on this box.
  Causality is explicitly not claimed (review nit): the hash change means
  the two sides walk different trajectories for 20,000 ticks, so plan
  counts and wall time diverge for workload reasons alone; the delta is
  a measured wall difference on divergent work, not isolated fix
  efficiency. The world hash differs
  from old code — expected: farmers now end ≤1 step from their stance.
- Gates: `cargo fmt --check` clean; `cargo clippy --offline --all-targets
  -- -D warnings` clean (pre-existing manifest `[lints]` warnings only);
  `cargo test --offline -p ruage-sim --no-fail-fast`: **711 passed / 9
  failed / 21 ignored** = baseline 710/9/21 + the 1 new test, zero new
  failures. The nine names are the pre-existing set (all among the 16
  named in `2026-12-16-0033-signoff.md`, none farm-related — the farm
  suite itself is 20/20).

## Stability

Attacked:

- **Grant-tick progress reset**: the fixture reproduces the exact window —
  at the farm's rate the kept fraction is exactly 0 on every grant tick,
  which is where the motion guard misses. Position is now constant from
  settle through that tick in both the fixture (exact raw equality) and
  the villager-152 replay (per-tick `--dump` loop, ticks 75–140 after the
  save: constant `(13.85, 17.51)` at dump resolution, carry 4→5 at tick
  124 — the old slide tick — path 0 throughout; old code at tick 124
  showed `(13.88, 17.50)`, path 0 only after spending the tail).
- **Settle-tick move still executing**: the drop lands after `move_bodies`,
  so the settle tick itself relies on the existing guard. On a fresh
  arrival the kept fraction that tick is the rate (> 0), so he stands and
  the tail drops unspent. The residual case is named, not hidden, and the
  review round traced it to the legacy-save boundary only: every entry
  into a spot in states this code produces starts progress at 0 (the
  between-spots kept fraction is exactly 0 at the farm's dividing rate,
  and re-orders/retasks reset progress), so no reachable settle tick is
  also a grant tick. A foreign save loaded with progress == scale − rate
  and a live tail could make the first taking tick a grant tick and spend
  the original one step once, after which the drop lands. Bounded,
  accepted as a nit under owner scope A.
- **Settled-outside farmer**: the walled-out fixture still passes
  (stationarity + flat-planning pins), and behaviour there is at parity:
  on the entry tick with progress == 0 the tail steps once within the
  one-step radius onto the stance in old and new code alike (the drop
  lands after that move); thereafter the removed tail is one a refused
  stand would otherwise keep. The stand arm is unchanged.
- **Same-tick replant deletion (review nit, recorded follow-up)**: the
  drop application (`step.rs:46-48`) removes whatever route exists after
  `move_bodies`, including a route planted earlier that same tick — a
  brimming Return route, the spot-advance plant if a drop tick coincides
  with the completing grant, or a `replan_after_ground` route. Each costs
  one wasted plan and recovers by the designed route-less/replan
  fallbacks; semantics are the pre-existing builder precedent. Recorded
  here so a future reader does not rediscover it as a new bug.
- **Route-drop ordering vs `move_bodies`**: unchanged globally — drops
  still apply after the movement pass beside the seats (`step.rs:46-48`),
  so the builder step-out precedent is untouched. The new push is
  farm-gated (`is_farm && settled_at_spot && route has points`).
- **Generic gatherers deliberately untouched** (owner scope): a
  lumberjack/miner tail can still be walked on his grant tick by the same
  progress-reset window; that is out of scope here, recorded so it is not
  mistaken for covered.
- **Crowd/separation ruled out by alone-reproduction**: the RED fixture is
  one farmer, no other bodies; the slide fires there, so no collision or
  seating machinery is in the causal path. The all-held arrival arm
  (crowded, `at_node`) sits before the farm take arm in the chain and is
  not wired here — a crowded farm arrival held by that arm keeps its
  existing behaviour.

Own errors: none known in this round beyond the named residual above. RED
output, counts and probe numbers are as measured in the build session;
`cargo test -p ruage-sim` without `--no-fail-fast` stops at the first
failing binary (`click_spot`), which is why the full-suite figure above
was taken with `--no-fail-fast`.
