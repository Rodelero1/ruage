# Review — ADR 0039 amended: drop-off choice stated universal; misread build discarded (2026-12-28)

Docs-only amendment to the unsigned ADR 0039 draft. The owner's drop-off
message (villagers prioritising the lumber camp over a closer Town
Centre; wanted universal — TC universal, mill for food, lumber camp for
wood, mining camp for stone/gold, nearest relevant) was first misread by
this session as a build request: a builder round produced an uncommitted
RED/GREEN ranking diff and a review round started. The owner then
corrected the scope — *"I didn't want anything to be built, I wanted to
fine-tune ADR"* — so the review was interrupted before any verdict, the
builder's two files (`crates/sim/src/world/sites.rs`,
`crates/sim/tests/gather.rs`) were restored to HEAD, and `git diff HEAD`
verified empty before this amendment began. Nothing from the build
landed; no probe is owed for work that does not exist in the tree.

**What the fine-tune states:** ADR 0039's wall section now opens with the
choice rule — the nearest relevant building, by wall and never by anchor:
Town Centre universal, mill for food, lumber camp for wood, mining camp
for stone and gold, the Town Centre's whole area counting with its middle
never reached. Witnesses read this slice: the dat per-variant lists
(`[109, camp]` for every gather variant in `config/gamedata/units.toml`,
named by `config/economy.toml:76,89-103`) and the live choice at
`crates/sim/src/world/sites.rs:589-620`. The nearest-wall bank row itself
stays pending in its own area and is not claimed by this record's aliases.

## Performance

- Zero code diff from this slice (`git diff HEAD` empty at landing;
  staged paths are docs only); no probe possible or owed.
- OCR: no new pass was run for this amendment — the previous pass's only
  finding (low, maintainability) was on the discarded build diff in
  `sites.rs` and is moot with that diff reverted; the ADR Markdown is
  excluded as `unsupported_ext` in any case, as in prior draft slices.

## Stability

- **Attacked the discard:** `git status` showed only the builder's two
  files modified before the restore; both were restored by name, and the
  tracked tree verified identical to HEAD (`33085c9`) afterwards. The
  review subagent was interrupted, not left running against a reverted
  tree.
- **Attacked the new bullet's truth:** the relevant set is read from
  content, not asserted from memory — every gather variant's dat row
  lists the Town Centre plus exactly its camp. The bullet specifies the
  choice (nearest relevant, by wall) without specifying the ranking
  measure, so it claims nothing live code contradicts.
- **Named, not built, not claimed:** one research finding from the
  misread build is preserved in the top compact of `docs/next-step.md`
  for a later owner decision — the ranking measure is Chebyshev while
  the original's box-to-box distance (decomp
  `unit_action_distance.cpp:47`) is Euclidean, which in diagonal
  geometry can still pick a camp over a strictly nearer Town Centre.
  The builder's RED witness for that case was discarded with its diff
  and would need to be re-established test-first if the owner ever
  wants it built.
- **Own error, named:** reading a statement of the rule the owner wanted
  recorded as a request to change behaviour. The correction cost is
  recorded here and in the compact so the next session asks which of
  the two a short message means before dispatching a build.
