# Review — ADR 0039 amended: the farmer's triangle walk governs inside the plot (2026-12-28)

Docs-only amendment to the unsigned ADR 0039 draft, on the owner's
observation (2026-12-28): the "farmer who walked" passage seems superseded
by the rule that the farmer walks in a triangle over the farm. Checked
against the code and the signed farm record: both walks are real, and they
are different walks. The withdrawal in the draft is about the approach
walk (a man a tile away from the plot walks in — correct walking, before
he starts work). Once inside the plot, the working walk is the signed
three-spot cycle, and for farms that cycle, not stillness, is the rule.
The draft's "a man at work does not move" sentence read as if it covered
farms; it now says so explicitly. Draft remains unsigned.

**Prior implementation (read 2026-12-28):** three fixed spots at footprint
eighths (3/8, 3/8), (3/8, 5/8), (5/8, 1/2) via `farm_spot_point_of`
(`crates/sim/src/world/sites.rs:336`); switch after 2 whole food at a spot
(`crates/sim/src/world/step.rs:395`, `FARM_SPOT_FOOD` at
`crates/sim/src/lib.rs:492`); taking only while settled within one step of
the spot's stance (`step.rs:1761-1779`). The stillness invariant itself is
stated at `crates/sim/tests/invariants.rs:13-16` with the farm spot cycle
named there as the exception.

**What changed:** the withdrawn-inference bullet now ends by separating
the approach walk from the working walk; the farm sentence spells out the
triangle (spots, two whole food, loop order, settled-to-take) and states
that the signed cycle supersedes any stillness reading for farms; the
Evidence witness line gains the spot/switch/constant sites; a dated
Status amendment line records the change in the draft itself.

## Performance

- Docs-only amendment: no `crates/` change is staged by this slice (the
  tree separately carries the drop-site build round's uncommitted diff,
  untouched and unstaged here); no probe possible or owed.
- OCR (`ocr_review`, workspace, exclude `AoE2DE/**`): 1 low finding on
  `crates/sim/src/world/sites.rs` — the drop-site build round's in-progress
  ranking diff duplicating `wall_gap` geometry. That finding belongs to
  the drop-site slice's review round, not to this docs amendment; recorded
  here so it is not lost, adjudicated there. The ADR Markdown itself was
  excluded as `unsupported_ext`, as in prior draft slices.

## Stability

- **Attacked the two-walks separation:** approach (outside → plot, the
  withdrawn inference's scene) vs working (spot → spot inside the plot,
  the signed cycle). The amendment names both by their witnesses and
  states which governs farms; a reader can no longer take the stillness
  sentence as the farm rule.
- **Attacked spot facts:** eighths, two-food switch and loop order read in
  code this slice (`sites.rs:336`, `step.rs:395`, `lib.rs:492`), matching
  the signed farm record's stated spots and count — no number rests on
  the bank row alone.
- **Attacked scope creep:** the amendment claims no new rule; the cycle is
  restated from its signed record with file witnesses, the draft stays
  unsigned, and the interleaved pending rows are untouched.
- **Shared-tree hazard, named:** the drop-site build round is running in
  this tree concurrently; this slice stages only its four docs paths by
  name, and the build's code stays uncommitted for its own review round.
