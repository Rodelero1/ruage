# Crosscheck 2026-11-29: is 0018's crowd mechanic resource-general?

*Question from the owner: the crowd mechanic (jam, press to any depth, same-kind
re-target, no seats) — truly resource-general, or tree-specific in evidence/code?
Method: project evidence order — (1) tree, (2) original game, (3) adjacent sources.
This note does NOT redo `docs/reviews/2026-11-28-0018-crosscheck.md` (already landed);
it only checks the 2026-11-29 self-contained rewrite for drift against what that
crosscheck verified, plus the resource-generality question.*

## 1. The tree: the same-kind test and the gather arm are resource-general in code

- **Same-kind test: `slot == other`, no per-type branch.** `crates/sim/src/world/gather.rs:129-135`:
  `(EntityKind::Resource(slot), EntityKind::Resource(other)) => slot == other && entity.amount.raw() > 0`.
  `slot` is the resource column (seeded at `crates/sim/src/world/seed.rs:405` as
  `EntityKind::Resource(node.slot)`); wood, bush-food, gold, stone are all
  `EntityKind::Resource` with distinct slots, so all four take the identical path.
  CONFIRMED code-general.
- **Gather arm refusal/re-target is generic over `Resource(_)`.** `crates/sim/src/world/step.rs:1552-1563`
  (spent node → `nearest_like`, any resource), `:1564-1567` (`is_resource` matches any
  `EntityKind::Resource`), `:1609-1632` (refusal count → `nearest_like_free`, any resource).
  No wood/gold/stone/food branches anywhere in the arm. CONFIRMED code-general.
- **Take geometry is uniform across resources.** `node_radius` (`crates/sim/src/lib.rs:3443-3448`)
  returns `scale/2` for every non-unit, and `solid_boxes` (`lib.rs:3484-3486`) builds the
  same one-box for every `Resource(_)`. The box-gap take rule (D285, `step.rs:1572-1591`)
  therefore measures identically at a tree, bush, mine. CONFIRMED code-general.
- **The one tree-specific branch is felling, not crowd.** `step.rs:1674-1679`: only a resource
  node with `hp > 0` (trees; bushes/mines carry 0, `docs/prior-art.md:1194-1197`) is chopped
  before yielding. It sits *after* arrival and does not touch jam/press/re-target/seats.
  No crowd-logic tree-specificity found.

## 2. The original game: every crowd observation cited is about trees — absence stated

Sources re-read, not re-fetched: `docs/archive/research/gather-seating-evidence.md:22-35`,
`movement-in-the-binary.md`, `behaviour-diff.md` rows 24/28, parity-plan P8/P8b.

- **Jam / no-seats ("men bump and stand, no private places").** Capoch guide: *"3 villagers
  to the same tree … stand still"*; corner-tree trick (forum 289465; r/aoe2): blocked villager
  retasks to *"nearest available tree"* / *"closest available target"* in a tree context.
  **All tree/wood. No bush, gold, stone, or farm crowding report cited anywhere.** GAP for
  non-wood in evidence (absence, not counter-evidence).
- **Same-kind re-target.** Same reports as above, plus the aoe2mc replay model (`NEXT = 5`
  tile search for the next resource of the same kind, issue #4063). The model's rule is worded
  generically ("same kind") but the player reports instantiating it are tree-only, and the
  binary/decomp contribute **nothing**: the decomp has no gather code at all
  (`gather-seating-evidence.md:9-15`, confirmed by the 2026-11-28 crosscheck web leg), and the
  collision block has no resource test of any kind. So: mechanism is resource-blind by
  construction (nothing to be tree-specific *in*), but *observed* re-targeting is wood-only. GAP.
- **Press to any depth.** Binary depenetration computed-and-discarded at all three live sites
  plus one dead duplicate, none writing into a unit position (crosscheck HD leg, CONFIRMED).
  The movement block never tests resource type, so press-depth is general **by mechanism**,
  not by per-resource observation. No source shows a gold/stone pile-up. Mechanism-general,
  observation-gap.
- **The one resource-general measurement: take distance.** `behaviour-diff.md:82` row 28:
  owner-save bodies at 0.641 / 0.702 x3 / 0.935 x3 **round a tree, mine and bush** — the box-gap
  take rule is evidence-backed for wood, gold/stone (mine), and bush-food alike. CONFIRMED general.
- **Bush-to-farm non-crossing.** Owner-ruled (D291), not binary-read; 0018's *"a forager with no
  bush in reach stands"* correctly attributes nothing to the game beyond the owner's word. No drift.

## 3. Adjacent sources: generic searches, no per-resource placement anywhere

- **genie** gather search (`docs/prior-art.md:1752-1766`): breadth-first from unit tile, LOS+5,
  at most 30 reach-tested objects; candidate filter is amount + auto-gather-as-kind — generic
  over resource types, no per-type placement. Facts only, nothing copied (AGPL-3.0).
- **openaok**: traffic/standing-boxes/`KeptApart`, no per-resource gatherer placement; group
  exemption is formation-scoped and villagers never join formations
  (`docs/prior-art.md:316-368`). Nothing resource-specific to take.
- **openage**: units never obstacles (`path.h:17-26`) — not applicable.
- None of the three distinguishes wood/bush/gold/stone in crowd handling. Consistent with a
  general mechanic; contributes no per-resource evidence either way.

## Verdicts per 0018 claim

| 0018 sentence | Verdict |
|---|---|
| Crowds jam; every man's goal is the ordered tile (§9, §"Crowds jam") | Code-general CONFIRMED; game-observed on **trees only** — bush/gold/stone/farm jamming is a GAP (no source contradicts; none shows) |
| No press floor; overlap to any depth (§10) | CONFIRMED general **by mechanism** (movement block has no resource test; discard holds at all sites) |
| Same-kind re-target, never across types (§7, §"A refused square answers same-kind") | Code-general CONFIRMED (`slot == other`); game-observed on **trees only** — gold/stone/bush re-target reports absent (GAP) |
| No seats; take when box is against node (§13, take rule) | Code-general CONFIRMED; take *distance* evidence-backed for tree/mine/bush (row 28); seatlessness observed on trees only |
| Forager with no bush in reach stands (bush-to-farm cut) | Owner-ruled, correctly unattributed to binary. No change needed |
| Pause [0.25, 1.50] s; depenetration discarded at all sites; 0.95/1.0 working values; two open alternatives | Amendment drift check below |

## Amendment drift check (vs `docs/reviews/2026-11-28-0018-crosscheck.md`)

- **Pause range: precision lost, meaning kept.** The crosscheck verified bytes 1.25/32767/0.25
  → exactly [0.25, 1.50] s. The rewrite says only "bounded span" (§4 history, §"Evidence",
  `0018:18,38`) — the numbers appear **nowhere** in the file. Not a contradiction, but the one
  exact constant the HD leg nailed is no longer stated. Recommend restoring "[0.25, 1.50] s
  (uniform draw)" in one place.
- **Depenetration: no drift.** "Computed in full and discarded … at every call site (three live
  sites plus one dead duplicate)" (`0018:20,38`) matches the crosscheck's correction exactly.
- **0.95/1.0 as working values: no drift.** "Ninety-five percent occurs at exactly one site …
  working values, not the game's constants" (`0018:26,38`) matches the DE leg.
- **Two open alternatives: no drift.** "A lateral step, or stepping through the paused body"
  (`0018:18,41`) matches; `0018:32`'s "still unnamed in code" correctly means unimplemented,
  not unnamed in prose.

## Resource-generality verdict per resource type

- **Wood: code-general + evidence-backed** (Capoch, corner-tree trick, r/aoe2, aoe2mc model).
- **Food-bush: code-general; take-distance evidence-backed** (row 28 standoff); jam/re-target
  player reports absent — GAP on the crowd half.
- **Gold / stone: code-general; take-distance evidence-backed via mine standoff** (row 28);
  no piling or re-target report — GAP on the crowd half.
- **Farm (building): correctly excluded** — one-farmer rule is separate code (`gather.rs:303-333`),
  and 0018 does not claim crowd-generality for farms.
- **Other (animals): out of scope** — family-based matching (`gather.rs:138-151`), untouched by 0018.
