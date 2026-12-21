# Review — tier/cost open items research (DE → HD → decomp → openaok) (2026-12-21)

Docs-only research slice. Zero `crates/`/`config/`/`tools/` lines (`git diff HEAD` on those
paths verified empty). Full findings: `docs/archive/research/tier-cost-open-items.md`.

## What landed

- The findings note (above) and a dated `docs/prior-art.md` entry: for each of the three
  open items (waypoint substitution, search-window margin/driver, held-place re-seat),
  what each of the four rungs gives, including the attempts that found nothing.
- `docs/next-step.md` compact recording the outcome; the ADR 0038 draft is unchanged —
  all three open items stand as drafted.

## Performance

- Zero engine diff; no probe possible or owed (read-only research).
- Measured this slice: DE exe strings pass 287,424 lines with **zero** hits for the HD
  mover log lines (mid-level / smoothing / tile-based / faking / repathing); HD strings
  21,993 lines with the substitution arm verbatim at line 8781 and the full ladder
  present; decomp clone @ `84f354f` (blobless, targeted `git show` reads: resolver,
  search bounds, mover slices); openaok clone @ `3dc1c63` (pathfinding + worker +
  movement systems read in full).
- No cargo run: no Rust touched, and offline resolution in this environment is broken
  (recorded since the 0036 draft).

## Stability

- Attacked the DE absence: zero string hits prove the log lines are gone from DE, **not**
  that DE lacks an equivalent counter internally — the note says exactly that and claims
  no more.
- Attacked provenance per rung: openaok is a reimplementation, so its crew-spot/re-seat
  design is recorded as a labelled analogue, never as the original's rule (its own
  comments asserting original behaviour are not counted as evidence). The decomp targets
  AoC 1.0c/PS2, so its mover absence is consistent-but-not-proof for HD 5.7; only its
  readable resolver C++ is claimed, and only as corroboration of the earlier HD reading.
- Attacked the margin hunt: the HD pseudo-C corpus path from the November reads does not
  exist on this box (`/opt/data/tools/rea` absent, filesystem search empty) — recorded as
  the blocker, with the two ways to unblock it named in the compact.
- Refused: disassembling the 72 MB stripped DE binary for string cross-references in this
  slice (disproportionate, and DE's rewritten mover likely answers a different question
  than the HD-shaped draft); editing the ADR 0038 draft on research that settles none of
  its open items.
- Own errors this slice: none in the landed diff. One scope correction mid-slice: the
  first decomp reads landed in PS2 assembly slices of the same names; the PC branches and
  the `unit_action_resolve.cpp` slice were located by tree search before any claim was
  written from them.
