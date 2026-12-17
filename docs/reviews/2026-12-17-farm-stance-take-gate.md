# Review — settle/take separation for the farm stance (2026-12-17)

Post-landing commit-scope OCR of `a02c1d6` found one medium: bounding `stance` to the diagram
spot made a walled-out farmer press/replan indefinitely and contradicted the stance doc
invariant. Remedy landed via build-review-loop (build muse-ember-1.1 / review
deepseek-v4.1-flash): review round 1 NOT AGREEMENT (settled-outside oscillation, major),
round 2 AGREEMENT. 6 files vs `a02c1d6`.

## What landed

- `stance` is the planner-certified settle point again at all four recording sites (order
  init, spot advance, deposit resume, motion replans); `farm_stance_inside_plot` deleted.
- The plot bound is now the TAKE GATE in `decide`: `taking_at = settled_at_spot &&
  farm_body_inside_plot(farm, farmer)` — farmer centre inset by his body radius inside the
  footprint rect, fails closed on either entity unitless or no footprint (`sites.rs`).
  This also closes the earlier rect-boundary/body-radius low.
- New stand arm (`step.rs:2042`): settled outside the plot with the gate closed, the farmer
  stands at his stance (`(ZERO, ZERO)`) instead of falling through to the generic anchor walk.
  Placed after `taking_at`, so settled+inside still tills. He stands for the order's life —
  the square-refusal retask block is `is_resource`-gated and never owns a farm man
  (comment corrected at landing per reviewer text; original wording claimed a retask path
  that cannot fire).

## Performance

- Churn pin (walled-ring fixture, `routes_planned()` seam): pre-fix **100 plans in ticks
  1500..3000** (repaths total 199, fixture 6.00s) → post-fix **2 plans total** (fixture
  0.85s), position stationary at stance every tick, carry 0, task still `Gather`.
  Reviewer reproduced both REDs by mutation (churn pin on HEAD sources; stationarity pin
  with the stand arm removed: away-from-stance on 750 of 1,499 ticks) and restored
  byte-identically (hash proofs).
- Probe unchanged: `first=63 full=585 deposit=627`, wall 0.25s/60k. Suite (reviewer re-run,
  identical tree): **705 passed / 10 failed / 21 ignored** — baseline-10 subset of
  `2026-12-16-0033-signoff.md`, zero new; farm 19/19, invariants 7/7. fmt/clippy clean.

## Stability

Attacked: churn-pin seam honesty (`routes_planned` counts every `plan_path_with` attempt,
including `replan_after_ground`'s — the pin measures the claimed churn); stationarity not
vacuous (progress arm cannot fire at `progress == 0`; end-state `Gather` excludes
idle/finish; flat plans exclude replan-stand; arm-removal mutation restores oscillation);
take-gate inset arithmetic vs the invariant fixture's body rule (identical radius inset);
settled+inside still tills (arm order traced); unitless-farmer fail-closed; long-term fate
(zero delta clears `stalled`, refusal block resource-gated → stands for the order's life,
no scans, no busy path); collateral diff audit (only intended hunks).
OCR disposition: workspace `ocr_review` timed out at 600s in review round 1 (known cause:
OCR `git grep --untracked` traversing the 8.9 GB untracked `AoE2DE/` tree); round 2 ran
health + preview only. Commit-scope OCR over this landing commit (`e451bde`) completed
clean after the push: 5 code files reviewed, **0 findings**, 0 tool failures (8m57s) —
recorded here at landing amend so the file, not only the chat, carries the result.
Skipped, with reason: reviewer's optional pin tightening (assert tick-1500 position equals
recorded stance and `progress == 0`) — instrumented proof exists in the review round and the
pin already discriminates by mutation; adding assertions that restate instrumented facts was
judged churn, not coverage.
Own errors this slice: the first build brief overstated churn as ~per-tick; measured was
1 per 15 ticks (100/1,500) — the bound was still exceeded 10×, and the understated rate is
recorded here rather than the brief's guess.
