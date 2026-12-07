# Review — stop-at-contact for walking and gathering (landed 2026-12-08)

## What changed
Production (3 files):
- `motion.rs`: (a) a body that is still walking is never past — planning-time staleness cannot excuse walking
  into it; (b) a landing that presses strictly inside a live non-mate body's box is refused (`WaitBlocked`),
  while holding contact, sliding out, walking out, and stepping *onto* the face stay taken. Pause still picks
  the older to continue (higher id stands); the existing re-plan steers the younger round; no room keeps the
  old route and the past rule walks the winner through the paused loser (corridor exception, D210).
- `lib.rs` `plan_path_avoiding`: the goal-inside shift to an arrival-side face is skipped for `Gather`/`Build` -
  a job's goal is the work itself and its own arm answers a crowd round it; shifting the goal onto a bystander's
  face moved the job (measured: a builder's stand slid a tile west behind a stepping-aside walker).
- `lib.rs` `arrival_seat`: the overlap trigger counts touching (U36 `<=`) - a man queued at contact is owed the
  next free spot along the node's side, which files crowds round nodes instead of stacking them.
- `step.rs` Build arm: disc-overlap with the footprint counts as on it - a builder overlapping the edge from
  outside steps out to the nearest edge instead of walking at the anchor (measured: orbited 58 raw out for
  2,400 ticks, never starting).

Tests (9 files): six stale touch/press allowances restated to the ruled floor (contact instead of one step of
overlap; raw-int compare for the 0.40 float dust); the ten-men/one-place/converge scenes now pin queue-at-contact
plus no-overlap; corridor/open-field head-on pin engagement + stand band.

## Performance
- `overlap` bin: **16.87 s** on final HEAD vs **37.27 s** baseline (measured twice, 17.04/16.87). No new cost -
  the hold-off stands skip multi-leg scans; replan cadence is unchanged in shape (every non-past contact).
- Full suite `--no-fail-fast`: **213 suites green**; the only failures are the 6 triaged pre-existing reds
  (click_on_a_building east, click_spot, contact_needs_one_collision, group_move, right_of_way, modifiers ×2),
  suite-for-suite identical to BASE. `replan.rs` (triaged red at BASE) is green again - the open-field rester
  is rounded without entering.
- `cargo clippy --offline --all-targets -p ruage-sim -- -D warnings` clean; `cargo fmt --check` clean.

## Stability
- Attacked and fixed: head-on ghosting (-6209 raw) and gather stacking (-1724 raw) - both reproduced first as
  failing fixtures, both green after (min gaps +0/+1 raw). The ghost mechanism (fresh-stamp replan making every
  mover past on alternating ticks) is named in the code comment.
- Attacked and fixed: builder orbit (anchor-aim + whole-step rescale 2-cycle, exposed by the new approach line,
  verified present at BASE dynamics and failing only by phase luck) - stepped out to the edge, house builds.
- Attacked and standing: corridor walk-through preserved (past still ghosts stopped bodies; knights sidestep at
  box gap ≥ 0 with the younger standing 3 ticks). Rester chain preserved (replan + pause, then past).
- Attacked and ruled: ten-on-one-bush overflow queues second-row at contact (0.62 out) instead of stacking -
  the per-man touch band now exempts men holding a queue; 0024's all-held retarget (leave for a free source)
  stays the open production item that would move them on.
- What this does NOT do (named): 0024 all-held wait/retarget in production (gather STALLED counting still keys
  on arrived-not-at-node only); `replan.rs` open-field dodge still uses the corridor scene (untouched).
- OCR adversarial review: ran on the landed diff with the session-model override (gateway rejects kimi-k2.7-code;
  per-run env only). 6 findings, all test-hygiene, no production bugs, no files cut: (1) converge oracle vacuous
  without liveness - FIXED (end-at-bush pin); (2) replan pause-window subsumed by the floor - ACCEPTED as
  diagnostic with a note; (3) one_place queue bar single-tick - FIXED (sustained 40+ ticks); (4) continuous
  closest-pair vs heterogeneous radii - FIXED (min dist-reach); (5) hardcoded 800 step - FIXED (derived);
  (6) touching waiter exemption + eprintln noise - FIXED (contact-queue check, print removed).

## Ledger
- Systematic-debug loop: 2 repros watched failing first; 5 stale-allowance restates (same ruled floor, names kept);
  3 production changes (past fix, press refusal + contact landing, goal-shift scope, seat-touch trigger, builder
  step-out), each verified by the focused suites before the full gate; 1 bisect with verification (a 17-line
  scratch run that proved the build failure was phase-shift, not refusal).
- Standing items for the owner: 0024 all-held wait/retarget in production; seat-trigger `<=` is load-bearing
  only where exact contact arises (queues touch by construction now).
