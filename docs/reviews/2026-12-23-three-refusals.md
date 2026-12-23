# Review — unreachable aim given up on the third refusal (2026-12-23)

Behaviour slice under build-review-loop, agreement round 1 (build `general`, review
`review`; both loaded their loop skills, named in their summaries). Owner ruling
2026-12-23: *"3 tries would do"* — an unreachable aim is approached, then skipped fast.

## What landed

- `crates/sim/src/world/motion.rs`: `REPLAN_TICKS: u64 = 20` → `OFF_GRID_FALLBACK_REFUSALS: u32 = 3`
  (:56, gate :504). The `stalled` refusal count now increments **before**
  `replan_after_ground` reads it (it read a tick stale before, so the old gate fired on
  the 21st refusal tick); the off-grid fallback therefore fires on the third refusal
  tick itself. Reset-on-taken, paused-continue and `end_walk` clear preserved.
- Witness `an_unreachable_off_grid_aim_is_given_up_on_the_third_refusal`
  (`crates/sim/tests/immediate_replan.rs`): gatherer at a palisade column's grown face
  (236000, 250000), pushing east into consecutive ground refusals; centre of the aim
  tile (230000, 250000) reached at exactly +8 ticks from first stand (3 refusals, then
  six 1000-raw steps west). The originally specced WalkTo scene could not witness this —
  measured twice, it alternates refusal/taken steps at the face and never stacks
  consecutive refusals; the gather walk re-aims at the node underfoot
  (`step.rs:2112-2114`) and feeds the same task-agnostic fallback. Same code path, not a
  detour around the gate (review-verified).
- RED watched failing first (build round, reproduced by review in a HEAD worktree):
  centre at +26 ticks on old code (stand tick 24, centre tick 50); GREEN +8.
- ADR 0038 draft amended (still unsigned): substitution paragraph settled with the
  counter divergence named (ours counts consecutive refusals; the original counts
  consecutive unreachable-waypoint updates — same count, different counter), twenty → three
  in Settlements, held-place paragraph settled as refused (another man never occupies or
  moves a working villager; press-in fixtures stand; sole mover is a foundation
  step-aside, `sites.rs:167` via `build.rs:261`).

## Performance

- Probe A/B, same generated data, reviewer-run in a temp worktree at HEAD `4bdc160`
  (symlinked untracked `config/gamedata/`): warm test wall new code **3.431 s** vs HEAD
  **3.777 s** (immediate_replan 0.63 s / 0.62 s, points 0.78 s / 0.84 s, repath_budget
  1.90 s / 1.82 s). Delta inside the run-to-run spread (repath_budget alone swings
  1.82–2.12 s): no measurable performance change. Acceptance replay not run (stated
  choice; the change only re-times a re-plan aim inside an existing refusal).
- Landing gates re-run by main after folding the two review nits: immediate_replan
  2 passed (0.66 s), repath_budget 1 passed (1.87 s), points 3 passed (0.77 s),
  `cargo fmt --check` clean. Review round: `cargo clippy --offline -p ruage-sim
  --all-targets -- -D warnings` exit 0 (manifest `[lints]` warnings live in untouched
  `crates/script`/`crates/harness`).
- Environment note: the first `--offline` test attempt failed verbatim (`no matching
  package named serde ... required by ruage-fixed`); one online run populated the cache,
  after which every offline gate above passed as quoted.

## Stability

- **Counter ordering attacked.** `decide()` (`step.rs:22`) runs before `move_bodies`
  (`step.rs:42`), so the `step.rs` readers of `stalled` (:1846 `>0`, :2175 `==0`) see the
  prior tick's final value — moving the increment inside the loop cannot affect them
  same-tick. `replan_around_bodies` reads no `stalled` and still runs before the
  increment; `replan_after_ground` is the only intended new reader. On a WaitTarget
  finish, increment-then-`end_walk`-remove now nets 0 where remove-then-insert left a
  transient 1 — correct direction, no fallback-timing change. Paused bodies `continue`
  before the increment in both versions; reset-on-taken unchanged.
- **OCR (`ocr_review`, deepseek-v4.1-flash, health ok): 2 medium findings, both refused
  as blocking.** (1) The counter is the generic `is_a_wait()` count, not ground-only:
  pre-existing D279 semantics at HEAD (identical increment/read, just at `>=20`); the
  owner ruling lowered the threshold on that counter, and mixed-wait sequences still
  refuse the same aim (`replan_goal` preserves the off-grid point through body replans).
  A ground-only counter would be a new mechanism beyond the ruling. (2) Counter keyed by
  body, not cleared on order change: carryover needs a first-tick `WaitGround` after
  re-task with no taken step between, but order-time routes are certified — narrow and
  pre-existing. Accepted as wording nits instead.
- **Nits folded at landing:** test bound tightened from `<= 14` to the exact measured
  `== 8` (pins the third refusal, not a range that admits nine tries); ADR witness ref
  `motion.rs:897` → `:905` (`replan_goal` drifted with the diff's insertions). Both
  re-verified green above.
- **Own errors:** none material this slice; the build round's two failed WalkTo scenes
  are recorded in the test doc comment's geometry so the adaptation reads as evidence,
  not convenience. The ADR draft's Evidence line and the module docs were updated in the
  same diff, so no stale "twenty" survives under `crates/sim` (grep-verified by build).
