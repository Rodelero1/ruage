# Review — ADR 0038 amended: search window / action margin deferred out (2026-12-27)

Docs-only amendment to the unsigned ADR 0038 draft, on the owner's direction
(2026-12-27): the action-margin mechanism is read faithfully in the original,
but our solver has no search window for it to act on, so it should not be part
of 0038 — decide it later, if ever, when there is functionality for it to
attach to. Draft remains unsigned; no verdict taken or implied.

**Prior implementation (read 2026-12-27):** the margin claim lived in exactly
two places in `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` — the
Evidence "mover, read" bullet (search window = radius-sum + caller margin,
four sources, slot-75 `MaxRange` reading) and the Consequences "Traced,
named" bullet (driver whole, closing on "our geometric answer produces the
same shape either way"). Its bank alias was D348 ("the window is a per-unit
margin we have not read…"). The live solver it would attach to does not
exist by signed design: ADR 0033 settled the geometric solver as
always-answering reached-or-closest (`crates/sim/src/geometry.rs:523`), and
0038's own Decision retires the window's machinery (levels, budgets) wholesale.

**What changed:** D348 removed from the header aliases (28 → 27); the
Evidence mover bullet trimmed at the substitution counter (1,299 chars of
margin chain removed); the Consequences bullet replaced with "Deferred, not
decided here" (trace stays as evidence in
`docs/archive/research/tier-cost-open-items-owner-followup.md`, D348's bank
row stays pending, no route-parity claim); sign-off checklist counts updated
to twenty-seven with D348 named as remaining pending. A dated Status
amendment line records the deferral in the draft itself. Post-edit grep:
the only remaining margin/MaxRange/D348 mentions in 0038 are the deferral
lines (Status, Evidence pointer, Consequences, checklist).

## Performance

- Zero `crates/`/`config/`/`tools/` diff (`git diff HEAD` on those paths
  verified empty); no probe possible or owed for a docs-only deferral.
- OCR (`ocr_review`, workspace, exclude `AoE2DE/**`): 1 low finding, on the
  untracked foreign `.herdr-restore.json` (machine-local harness state —
  refused for this slice: not our file, not staged, its gitignore call is
  the owner's separate slice). Honest scope as before: 0038 itself was
  excluded as `unsupported_ext`; OCR substantiates nothing about the text.

## Stability

- **Attacked alias removal:** does dropping D348 orphan settled content?
  D348's other halves — the tier as stand-in, the mover's local search — are
  already disposed of by 0038's Decision (tiers retired wholesale) and by
  the signed geometric records; what remains uniquely D348's is the window/
  margin/driver question, which is exactly what is deferred. On sign, the
  checklist now deletes 27 bank rows and names D348 (with the process rows)
  as remaining pending, so signing cannot silently delete it.
- **Attacked the "same shape" claim:** the removed Consequences sentence
  asserted our geometric answer produces the same shape either way — with
  no window implemented, that parity claim was untestable. It is gone; the
  deferral bullet states the opposite explicitly (no claim of matching the
  original's windowed routes).
- **Attacked evidence loss:** the trace is not deleted from the repo — the
  research note and disposition summaries stand untouched as evidence for a
  later decision. Only 0038's claim on it is withdrawn.
- **Shared-tree hazard, named:** at slice start the working tree carried
  another writer's uncommitted deletions (the 2026-12-25 ageofrust files,
  and the matching hunks in `docs/next-step.md` / `docs/prior-art.md` /
  `docs/reviews/INDEX.md`). Those paths were not touched, staged or
  regenerated: this slice's compact therefore lives in this note and the
  ADR's Status amendment instead of a `next-step.md` top compact, and the
  review INDEX regeneration is owed once that foreign work lands. Staging
  was by name (`0038…md` + this note) to keep the two slices separate.
- **Own errors:** the draft's earlier "produces the same shape either way"
  sentence (landed 2026-12-23 with the follow-up research) claimed more
  than an unimplemented mechanism can support; this slice removes it.
