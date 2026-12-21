# Review — ADR 0033 amendment: ordered spot, not ordered tile (2026-12-21)

Docs-only terminology amendment to a signed record. Zero `crates/`/`config/`/`tools/` lines
(`git diff HEAD` on those paths verified empty). Owner instruction: an order names a spot,
not a tile — the game does not set a location by tile. Same correction already applied to
the 0037 draft earlier the same day; this addresses the signed 0033 crowd bullet they named.

## What landed

- `docs/adr/0033-ground-passage-and-the-walk.md`: destination phrasing corrected throughout —
  "ordered tile" → "ordered spot" (Context, Evidence ruling, witness line, Consequences),
  "an order to one tile orders every man to that tile" → "…to one spot… that spot",
  "a walk to a tile ends in the middle of it / the tile corner stays the placement anchor"
  → destination-square centre vs corner, "aims at a tile nobody can occupy" → spot.
- Amendment recorded in the Status block (dated, terminology only, no rule change, no
  re-verdict) and one checklist line, per the signed-amendment precedent in this tree.
- Nothing else changed: no bank, manifest, index, or code impact (this record's aliases
  were already deleted from the bank at its 2026-12-16 signing).

## Performance

- Zero engine diff; no probe owed (docs-only amendment, no behaviour text changed).
- Decision-id scan of content sections: clean (ids in alias header only, as before).
- No cargo run: docs-only diff; offline resolution in this environment is broken
  (`serde_bytes` absent from local caches, as recorded in the 0036/0037 notes).

## Stability

- Attacked every remaining "tile" in the file by classification: a tree blocks its tile
  until spent; terrain tiles are point-tested; the anchor tile and one tile of slack are
  footprint measures; tile search (absent deliberately), tile-only passage (retired) and
  the tile-centre function witness are genuine tile concepts. Zero destination-by-tile
  phrasing remains (grep: ordered spot ×4 + the three reworded sentences).
- Attacked provenance: amendment is owner-directed this slice, recorded as such in the
  Status block; the original 2026-12-16 signing sentence is untouched, so the record's
  history reads in order rather than rewritten.
- Refused: sweeping the same wording in code comments (e.g. the ordered-tile comment at
  the crowd-goal site) inside a docs amendment — that is a `crates/` change with its own
  review gate, named here for the owner to direct separately if wanted.
- Own errors: none in the landed diff.
