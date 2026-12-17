# Review — OCR follow-up fixes for the farm spot cycle (2026-12-17)

Owner-requested OCR check after the farm landing: OCR now responds (commit-scope review of
`9e5c113` completed, 8 findings). Orchestrator adjudicated each against code before fixing:
accepted — HIGH unbounded `stance`, gather same-tile route bypass, `unwrap_or(1)` footprint
fallback, probe `FARM=50`/carry literals, `tile_centre` doc; refused with evidence —
spot_food truncation (`take_amount` grants whole units only, `lib.rs:2366-2379`), motion
gate mismatch (`order_target` for Gather IS the task node, `motion.rs:1210`),
stance-before-plan (ZERO fallback aims at the identical diagram point). Fixes landed via
build-review-loop (build muse-ember-1.1 `rust-best-practices`+`tdd`, review deepseek-v4.1-flash
`rust-review`): agreement round 1 on the fix slice. 7 files.

## What landed

- `farm_stance_inside_plot` (`sites.rs`): a stance candidate stands only inside the farm
  footprint rectangle, else the diagram spot — applied at all four recording sites (order
  init, spot-advance overwrite, deposit resume, motion replans via `note_farm_stance`).
  A walled-off farm (closed palisade ring, planner end within the 2-tile reach gate) can no
  longer yield an outside-plot stance: RED on old code `tick 66: the farmer took from
  outside the plot … stance was recorded outside the footprint`, reviewer-reproduced by
  mutation; GREEN after, ring leak-free (16 segments, locally counted ids).
- `gather_route`: farm branch before the same-tile shortcut (farmer on the anchor tile now
  gets a planted route to Stop 1; pin via `routes_planned`, RED reproduced by reviewer
  mutation).
- `farm_spot_point_of`: footprint dims `.ok()?` (no silent 1×1), spot index only 0|1|2.
- Probe: `FARM` const deleted (`world.farm_unit()` from content); full threshold from the
  landed order's `Task::Gather { carry_cap }`.
- `tile_centre` doc: public contract stated (integration-test visibility, no bounds check).

## Performance

- Probe before/after identical (reviewer-reproduced): `first=63 full=585 deposit=627`,
  wall 0.30s/60k ticks. No engine behaviour change on open ground; suite (reviewer re-run):
  **705 passed / 10 failed / 21 ignored** offline — baseline-10 subset of
  `2026-12-16-0033-signoff.md`, zero new; `tests/farm.rs` 19/19 (3 new: walled, anchor-tile,
  Stop-1). fmt/clippy `-D warnings` clean.

## Stability

- Attacked: all four stance sites grepped for a fifth missed write (none); `note_farm_stance`
  farm-gating and non-farm ZERO unchanged; walled-fixture teeth (closed ring, spawn outside,
  order accepted only via the 2-tile reach gate — the exact geometry that produced the
  outside take); same-tile reorder side effects (non-farm still empty route; farmer at Stop 1
  takes via diagram-stance fallback); `farm_spot_point_of == None` trace (inert, not frozen:
  falls through to the generic anchor walk, never takes — reachable only on malformed farm
  data, reviewer-classed consider-level, accepted as-is); probe `farm_unit()` timing (after
  `seed_from`) and `carry_cap` read (after the order lands, no panic).
- OCR (D209), folded in honestly: workspace-mode `ocr_review` failed operationally twice in
  this round — root cause identified by the reviewer: OCR's `code_search` runs
  `git grep --untracked`, traversing the 8.9 GB untracked `AoE2DE/` tree past its 10 s
  timeout. Commit-scope OCR (which worked for `9e5c113`) does not traverse untracked files
  the same way. Accepted from OCR this round: none obtainable in workspace mode; substituted
  by the manual audit above. Commit-scope OCR over this fix commit follows the landing push.
- Named follow-up (low, reviewer-found, accepted risk): the stance helper's rect test is
  inclusive, so a certified end on the plot edge (within one body radius) would settle with
  the body crossing the edge — looser than the invariant's whole-body rule. Unreachable in
  current fixtures (spots 9/8 tiles in; certified ends are tile-centre-quantised ≥0.5 tile
  in, radius 0.2). Fix when a fixture can reach it: inset the rect by the worker's radius.
- Own errors: build's first walled-fixture attempt shared one `next_id` across queued wall
  spawns, leaving the ring open (caught, recounted, RED re-watched — disclosed in its summary).
