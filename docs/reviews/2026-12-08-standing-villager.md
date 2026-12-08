# Review — standing villager is solid: refuse the penetration, re-plan round (2026-12-08)

## Claim

A villager on a plain walk never settles on (or walks through) a standing
villager: the first step that would land strictly inside another body is
refused and the walk re-plans round from outside. Touching the grown face
still presses (the solver's certified graze); pushes with no route, goal
arrivals, work walks, and walks that name a fellow body keep their old chains.

## Mechanism (two small changes)

1. `crates/sim/src/world/motion.rs` (`refusal`, one arm after the body loop):
   blockers non-empty + plain walk (`Task::Move { target: None }`) + routed
   (non-empty route) + landing strictly inside a blocker (`< half+reach` on
   both axes) + no blocker guarding the final goal → `WaitBlocked`.
   `move_bodies` re-plans from the unmoved position the same tick (the held
   filter includes the stander because the mover is outside), so the bend is
   round, not through. Goal-guarded landings skip refusal so arrival owns
   crowds and goal-sitters (`a_body_on_the_goal_is_never_entered` still
   0 repaths); unit-target and work walks keep their chains (D52).
2. `crates/sim/src/lib.rs` (`plan_path_avoiding`): the avoid list drops boxes
   the mover is already strictly inside (mirrors the `held` filter). Without
   it the solver's start-inside exit returns a one-point stub, the route
   drains, and the task layer dances on the site corner for ever (measured: a
   builder's re-plan from inside the base crowd came back a single point 1100
   raw ahead; the house then took 1 builder-tick of 500).

## Why this shape (measured)

- Stale route meets a body en-route (route predates the stop): old code takes
  the first inside landing (847 raw deep), re-plans from inside (held empty →
  straight), fresh stamp makes it past, and grinds to **4253 raw deep of 8000**
  with **12 re-plans** (`evasion::a_stale_route_never_stacks`, RED watched
  failing twice, deterministic). With the arm: no strict entry, both arrive.
- Corridor pair with no room slides past face to face (closest **8000 raw**,
  never strictly inside); the DE 2-tick ally pause still draws on the touching
  ticks (`moving_bodies::pause_releases_per_de` gate strict→inclusive).
- Open-field head-on: pass at **8006 raw**, both arrive (`head_on` restated
  from "must meet" to "never inside + both arrive").
- Forced meeting (`collision`): old code penetrates to **7299/8000**
  (mutation-proved via stash); new code holds every tick, arrives.
- Idle stander present at the order was already planned round (face graze
  only); new pin `a_blocked_unit_is_never_inside_a_standing_friendly_body`
  holds before and after.
- D320's open-field rester witness restated to round-and-never-inside
  (pause drawn, re-plan issued, rester unmoved, walker arrives); the past
  chain stays pinned where no room exists (`head_on` corridor rester, green).
- Stopped ex-mate (`group_overlap`): old code walks to **7593/8000**
  (mutation-proved via stash); restated to never-inside + rounds + arrives,
  stopped mate unmoved.
- Overlap newcomer vs working gatherers (`overlap`): the fixed +200-tick
  snapshot went vacuous (cycle shift); restated to judge every taking-tick
  over 600 ticks against the last taking position - which also showed the one
  movement seen is leave-and-return (legitimate re-seating), not
  moving-while-taking.
- Leveled onto `origin/main` (`f49a4c2` stop-at-contact slice, same
  territory): their fixtures already pin round-not-through, so the merge takes
  their superset assertions (engagement bound, chain invariants, arrival
  tolerance) and keeps the pause / rester-unmoved / got_past pins. Their
  goal-floor fix turned the `overlap` staggered RED spec green.
- Work-walk exemption is load-bearing: scoping the arm to plain walks
  (first version covered Build) stranded a builder via a stub re-plan from
  inside the base crowd — house took 1/500 ticks. The `held` mirror in
  `plan_path_avoiding` plus the Move-only gate restore it: 500/500.

## Performance

Replan counts on the fixtures: stale-route scene 12 → 1 re-plan; corridor
head-on bounded as before (no 600-sink; `replan` suite green). One extra
branch per contact tick only (blockers non-empty); the hot path (no blockers)
is a single `plain_walk` match. Full suite (`cargo test --no-fail-fast`,
2026-12-08): everything green except the five carried pre-existing reds
(`contact_needs_one_collision`, `right_of_way` HD-band, `click_on_a_building`
east-house, `modifiers` Town-Watch ×2) and the `overlap` staggered RED spec.

## Stability

Attacked: goal-on-body arrival (0-repath pin holds), unit-target contact
chain, crowd press/jam (`crowd_sent_to_one_place`, `overlap`, `invariants`,
`gather_motion`, `build` 12/12), corridor deadlock (slides past, no
standstill), D320 past chain (corridor rester green), walled-goal settle
(untouched - the inside-exclusion runs after the arrival-side hold is picked).
Pre-existing reds carried, not caused (verified identical on pristine main):
`contact_needs_one_collision` (unit-target pocket), `right_of_way` HD-band
pause (stale 0.25 s band vs ruled DE 0.1/0.5 s - 4 ticks now, 3 pristine),
`overlap` staggered stack floor (RED spec by design).
`make ai-review`: no LLM endpoint configured in this environment
(`resolve LLM endpoint` error), so no machine findings to fold in; the diff
was re-read by hand instead (both hunks + all six fixture diffs).

## Files

- `crates/sim/src/world/motion.rs` — the refusal arm (+ comment).
- `crates/sim/src/lib.rs` — inside-exclusion in `plan_path_avoiding`.
- `crates/sim/tests/evasion.rs` — 1 green pin + 1 RED-turned-green.
- `crates/sim/tests/collision.rs`, `head_on.rs`, `replan.rs`,
  `moving_bodies.rs`, `group_overlap.rs`, `overlap.rs` — restatements to the
  new rule with measured numbers.
