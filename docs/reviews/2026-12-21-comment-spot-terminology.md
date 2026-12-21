# Review — code-comment sweep: ordered spot, not ordered tile (2026-12-21)

Comment-only slice under `crates/` (the pre-commit gate therefore applies and this note
rides the same commit). Named up front: **this slice slips past test-first** — no RED test
can fail on comment text, so the build-review loop's typo/docs exclusion applies and OCR +
gates stand in its place, per the owner's "go" on the code half of the 0033 terminology
correction.

## What landed

- Four comment lines, tile → spot for what an order names, identifiers untouched:
  `crates/sim/src/world/sites.rs:812` and `:815` (every man sent to / goal is the ordered
  spot), `crates/sim/src/lib.rs:2129` (every man to the spot he was ordered to), and the
  test doc comment at `crates/sim/tests/planning_round_bodies.rs:82`.
- Every hunk is a comment line (diff inspected); zero code lines changed. Genuine tile
  wording stays: footprint/site tiles, `tile_of`, terrain tiles, tile search, and the
  `tile_centre` function name.

## Performance

- Zero executable diff: comments do not enter the binary, so no probe number exists to
  measure and none is invented. `cargo fmt --check` clean (exit 0, rerun uncaptured —
  see Stability).
- `cargo clippy --offline -p ruage-sim --all-targets -- -D warnings`: **could not run** —
  exit 101 at dependency resolution (`serde` absent from this environment's offline
  caches, the same breakage recorded since the 0036 draft slice). Not claimed green.
- OCR (`ocr_review`, workspace, exclude `AoE2DE/**`, model deepseek-v4.1-flash): first
  pass 1 low finding on the untracked `.herdr-restore.json` (machine-local harness state
  OCR swept up — not part of this diff and not staged; refused as out of scope, we do not
  commit it). Final pass over the landed diff: **0 findings** on the reviewed files.
  Honest scope: OCR's own path rules excluded the test file, so `planning_round_bodies.rs`
  is covered by the grep/diff inspection below, not by OCR.

## Stability

- Attacked completeness: post-change grep for destination-by-tile phrasing under `crates/`
  (`ordered tile`, `tile that was ordered`, `tile he was ordered`) returns zero. Broader
  `tile` uses in the touched files were classified one by one — footprint/site/terrain
  tiles and the tile search are genuine grid concepts and stay.
- Own errors this slice: the first scope grep covered `src/` only and reported three
  lines; the verification grep then found the fourth in a test doc comment — fixed in the
  same slice and the compact count corrected before commit. The first fmt exit reading
  was through a pipe (`exit:$?` was `head`'s, the same mirage a prior signing recorded);
  rerun uncaptured: true exit 0.
- Refused: renaming identifiers (`tile_centre` and kin) — they name genuine tile
  operations, and a rename churns call sites for no wording gain; acting on the OCR
  `.herdr-restore.json` finding beyond not committing the file (owner's call, separate slice).
