# Review — younger gives way by sidestepping (TC-lane loop) (2026-12-17)

Owner bug: three villagers by the TC (empty leaver eastbound, full carrier westbound in
front, third behind) sidestep to one side together, then the other, forever. Owner-selected
hypothesis 2: the younger (higher id) should give way. Build-review-loop: build
muse-ember-1.1 (`rust-best-practices`+`tdd`), review deepseek-v4.1-flash (`rust-review`),
agreement round 2 (round 1 NOT AGREEMENT on test fidelity only — code passed all attacks).
2 files: `crates/sim/src/world/motion.rs`, `crates/sim/tests/head_on.rs`.

## What landed

- The older man (lower id) keeps his route: in the `move_bodies` epilogue, a mover does not
  `replan_around_bodies` when every blocker is younger *and* will give way (`motion.rs:164`;
  sole caller of the replan, grep-verified). He stands at contact (press floor) until the
  younger clears. Any older blocker, or any blocker who cannot give way, → mover replans
  round the whole held list exactly as before.
- `will_give_way(blocker, mover)`: blocker is progressing (paused, or moved within the
  pause window+1 — window scales with tick rate) AND (heading into the mover, by the
  press-floor landing/convergence test; OR ally queue-leader whose goal lies beyond him;
  OR an avoidance route already drawn since the mover last moved). False positives delay
  the older's replan by at most that window, never freeze; false negatives fall back to
  pre-fix behaviour. Settled-at-work movers (taking Gather, spent-route Gather/Build)
  always replan as today (conservative fallback, comment scoped accordingly).
- The younger replans around the older at his own refused trigger (same pass; pauses are
  written after the pass, motion.rs:214) and executes the sidestep route after his drawn
  pause — pause-by-age and the DE band are untouched (corridor pause fixture green, unedited).
  `Clear` now carries the blocker `EntityId` through the walk/refusal threading.
- Root fix exposed by the gate: a taking gatherer (`progress > 0`) handed a zero delta in
  `move_bodies` now stands `Idle` instead of walking his stale route tail
  (`overlap::a_newcomer_does_not_move_the_working_gatherers` green by this block alone,
  mutation-verified by review). D246 semantics at the motion layer.

## Performance

- Pair head-on (engagement-window `routes_planned()` deltas, both encounter directions):
  plans **5 → 1**; older lateral deviation 93/88 raw (bound: two steps = 1,000) vs younger
  7,320/8,882; closest approach 8,003/8,001 against reach 8,000 (never inside). The pair
  fixture `the_older_man_keeps_his_lane_and_the_younger_sidesteps` is the mechanism proof.
- Trio TC-lane (authentic Gather→Return carrier, woodline lane): plans **16 → 4**, flips
  **[4,0,4] → [2,0,0]** (bounds ≤8 plans, ≤3 flips/man, measured with margin). Resolution
  is *slower* post-fix on this resolving scene (400 → 780 ticks: the older stands at
  contact while the younger sidesteps serially) — disclosed in the test doc as the accepted
  tradeoff for correct give-way semantics.
- Suite: **708 passed / 9 failed / 21 ignored** offline — baseline-9 subset of
  `2026-12-16-0033-signoff.md`, zero new. `ten_men_ask_for_one_bush_and_seven_press_into_it`
  flipped green by a one-worker timing margin (working 6 vs floor 7; HEAD-like measures 5)
  — recorded here as timing, NOT cited as mechanism evidence. fmt/clippy clean.

## Stability

- **Honesty about reproduction:** the live non-termination was NOT reproduced. Six
  owner-topology variants (leaver at the carrier's wall point / inside footprint, carrier
  timed on the real Gather→Return cycle, sealed lane) all resolve pre-fix in 359–411 ticks
  (flips ≤4, plans 7–38), on top of eight earlier diagnosis families (open, TC lane,
  corridors, doorway, 2v2, sparse/dense farm traffic) that also resolve. The trio fixture
  is therefore a bounded flips/plans regression on a resolving scene and says so in its doc;
  it does not prove the live loop's termination. Untested dimensions named by review: full
  game crowd around the TC (>3 bodies / fourth man) and same-tick group orders (fixture
  orders eastbound men a tick apart to avoid mate exemption). If the loop recurs live, those
  are the first two knobs.
- Attacked: gate placement completeness (sole caller gated; `replan_after_ground` is
  terrain-only); each `will_give_way` arm in both failure directions (bounded delay vs
  safe fallback); pause re-arm cadence (younger may stop-start 1 step/3 ally ticks while
  the older presses — pre-existing press/pause semantics, no livelock: stale `last_moved`
  expires `progressing` and the older replans); processing order (always lower-id-first:
  sorted insert + decide order — encounter directions permute, processing does not);
  Hammer A seat exception retained; zero-delta fix traced against node-gone and
  settled-outside-farm cases; corridor knights unchanged green.
- OCR: workspace `ocr_review` timed out in-loop (known AoE2DE `git grep --untracked`
  traversal); health + preview only. Commit-scope OCR over the landing commit follows the
  push, reported to the owner with its findings.
- Own errors: orchestrator's diagnosis-session storm figures (1,300–7,100 plans) were
  whole-run counters polluted by seeded-base activity — engagement-window deltas (above)
  are the honest metric and supersede them; build round-1 trio doc overclaimed
  non-termination ("for ever, nobody passed") against its own measurements — corrected in
  round 2 with bounds unchanged. The landing assert-message wording fix ("loop is back" →
  "trio regressed") was applied at landing per reviewer's Consider note.
