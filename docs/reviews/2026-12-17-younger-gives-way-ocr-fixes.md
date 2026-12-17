# Review — OCR fixes for younger-gives-way (settled blocker, dedupe, helper) (2026-12-17)

Commit-scope OCR of `19ec646` found 4 findings on `motion.rs` (1 medium, 3 low). All four
verified in code by the orchestrator, fixed via build-review-loop (build muse-ember-1.1
`rust-best-practices`+`tdd`, review deepseek-v4.1-flash `rust-review`), agreement round 1.
2 files: `crates/sim/src/world/motion.rs`, `crates/sim/tests/head_on.rs`.

## What landed

- **Medium — settled-at-work blocker exclusion.** `will_give_way` now returns false at the
  top (after the kind check) for a blocker settled at work, mirroring mover-side
  `settled_at_work` textually: taking Gather (`progress > 0`, the stale-route arm) or
  Gather/Build with spent route. RED fixture
  (`an_older_walker_replans_round_a_taking_gatherer_in_his_lane`): pre-fix the older walker
  planned **0 routes** in the encounter window standing at contact against the taking
  gatherer (first plan would come at contact+6 only via pause lapse); post-fix he replans
  in-window and arrives via detour ≤600 ticks. Reviewer reproduced the RED by disabling
  only the new block (hash-verified restore).
- **Low — blocker dedupe by id.** All three dedupe sites (crowded scan, press loop,
  `record_crowd`) keyed on body position only, dropping a second body settled on the same
  raw point before the age test. Now id-keyed everywhere. RED via the existing private
  `pause_freeze_tests` seam: `record_crowd kept [EntityId(9902)]` for two stacked bodies →
  both kept. Reviewer note (accepted): the two inline sites share the one-line pattern and
  carry no stacked-point test of their own — same fix, no behaviour risk beyond the pin.
- **Low — dead window branch.** `unwrap_or(u64::MAX) + 1` on a `.max(1)`-positive i64 could
  never fail conversion and would overflow if taken; now `unwrap_or(1) + 1` with the
  unreachable-but-safe reason commented.
- **Low — shared keep-seat helper.** `goal_inside_blocker_box(id, blockers)` extracted,
  called by both the gate and `replan_around_bodies`' `keep_seat`; body (incl. the
  `target_less` condition) identical to both inline copies, reviewer-verified; Hammer A
  fixtures green.
- Landing wording fix per reviewer note: the settled-blocker comment now says
  `next_waypoint` answers the route's first (leftover head) waypoint, not a "tail point"
  (`points.first()`, lib.rs) — mechanism unchanged.

## Performance

- Probe unchanged: `first=63 full=585 deposit=627` (wall 0.26s/60k, reviewer-reproduced).
- Suite (reviewer re-run, identical tree): **710 passed / 9 failed / 21 ignored** offline —
  baseline-9 subset of `2026-12-16-0033-signoff.md`, zero new; `head_on` 6/6, `farm` 19/19,
  `invariants` 7/7. fmt/clippy `-D warnings` clean.

## Stability

Attacked: exclusion placement (before window/progressing/aim reads — `will_give_way == false`
short-circuits to `younger_must_go_round` true) and predicate identity with `settled_at_work`;
stale-route mechanism end-to-end (zero-delta stand keeps `paths`, press scan re-arms the
younger's pause, heading/queue/stamp arms would all read true — mutation proves the RED is
attributable to the new block alone); window-bound honesty (older has no pause to wait out;
in-window replan + deviation + arrival cannot be met by standing); dedupe sites grepped for
remaining position-only keys (none; remaining `clear.at ==` sites are goal-box predicates,
intended); helper equivalence (pure `replan_goal` recomputed per site exactly as inline code
did, no intervening mutation); collateral hunks only as described.
OCR disposition: in-loop workspace attempt waived by evidence (known AoE2DE traversal
timeout; preview only). Commit-scope OCR over this landing commit follows the push and is
recorded at landing amend.
Own errors: none new this slice beyond the wording nit above, caught by review and fixed at
landing.

## Second OCR pass over `f2ddf47` (2026-12-17, same day)

Commit-scope OCR completed with 2 low maintainability findings, both verified identical
predicates in code and fixed at landing the same day (orchestrator-applied extraction,
suite as guard — full suite held at the baseline 9 failures, targeted head_on/farm/
invariants/overlap/replan green): the settled-at-work predicate now lives once as
`settled_at_work(id)` called from both sides of the contact (mover exemption and blocker
exclusion must agree by construction — signature later widened to `&Entity`, see pass 3), and `walk_the_step`'s `goal_guarded` check calls the
shared `goal_inside_blocker_box` helper (its `plain_walk` guard already proves the helper's
target-less precondition, so the answer is identical). No behaviour change intended or
measured.

## Third OCR pass over `7218544` (2026-12-17, same day)

Two further lows, both verified and fixed at landing: (1) the extraction had split
`younger_must_go_round`'s doc block — `settled_at_work` now sits above that doc so rustdoc
attaches the gate contract to the gate again; (2) `settled_at_work` re-scanned `find(id)`
though `will_give_way` already held the blocker entity — the helper now takes `&Entity`
(one `find` per side, none duplicated). Behaviour-identical by construction; full suite
held at 710 passed / 9 baseline failures / 21 ignored after the change. A fourth pass over
this commit follows; per the stop rule stated in the second-pass section, any further
low-only findings are recorded here as accepted follow-ups, not chased — both predicates
now have exactly one definition each in the file.
