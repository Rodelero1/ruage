# 0014 follow-up: the file records what was added, not what was deleted

*2026-11-30. Owner ruling: 0014 is not a record of what was deleted but of what was added — purge the earlier
decisions, removal mentions are redundant. Docs-only; no code touched.*

## What was done

- Retitled to what the engine does (routes come from the geometric solver); Status re-signed as the design record.
- Context/Decision/Evidence de-mirrored from the old search: each states the solver first, the game's tile searches
  second as the same question answered another way. The "gone from the engine" sentences are out.
- Consequences rewritten as what the design gives (Reached-vs-Closest contract binding every caller; grown boxes
  with contact-on-touch) plus the two live divergence pointers that belong to this design (replays register row,
  formations scope boundary). The coarse cost-table paragraph and the width-gate storytelling are cut — both details
  live in the three-tier retirement, which restates them in full, and this file no longer keeps a copy.
- The D-id alias line stays (the 2026-11-28 format rule requires it there); body sections stay id-free (grep ZERO,
  confirmed). Checklist keeps both amendment lines — the file's own changelog, not a deletion record.

## Performance

- Docs-only on a code-identical tree: the 944/2/23 full-suite baseline (reds the 2 known pre-existing `modifiers`
  Town-Watch failures) from this morning's DE-filter slice still describes this tree. Body id-grep ZERO; index regen
  unchanged at 283 rows.

## Stability

- Attacked the reframe for meaning change by diffing live rules before/after: the solver recipe, the contract, the
  caller obligation, the grown-box `max` rule, contact-on-touch, the gates, the two divergence pointers — every one
  present on both sides, verbatim where it matters. What left the file is migration history (budget-row rewrite,
  gate-time defect dating) and duplicated detail owned by the three-tier retirement; nothing a reader needs to apply
  the design. If a future tile-search port supersedes the solver, it amends this file — the record stays where the
  design lives.
