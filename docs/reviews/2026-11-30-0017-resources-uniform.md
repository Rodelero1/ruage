# 0017 follow-up: resources uniform — no mine exception

*2026-11-30. Owner ruling: the mine wording is nonsense — every resource node is one tile, clusters are honeycombs however arranged, and a clump of trees is handled exactly like the same number of mines or bushes laid the same way. Docs-only; no code touched.*

## What was done

- Reworded the two spots that singled out the mine: the story item now states the one-tile rule as given for mines and kept for everything, with the tree-clump equivalence explicit; the surviving rule now reads every resource alike, citing the seed centre and the per-node tile reader.
- No code change needed: the tree already implements the uniform rule — one tile per node, one tile box for every resource, one column test for the re-target. The wording was the only thing that made the mine sound special.

## Performance

- Docs-only on a code-identical tree: the 942/2/23 full-suite baseline (reds the 2 known pre-existing `modifiers` Town-Watch failures) from this morning's 0017 amendment run still describes this tree. Body-section id grep still ZERO.

## Stability

- Attacked the wording: no resource-specific branch is claimed where the code has none (felling stays where it belongs — after arrival, out of the crowd logic — and farms stay buildings, not resources). The saves already back uniformity: seven bodies on tree, mine, and bush alike.
