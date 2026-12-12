# ADR 0029: touch everywhere, bank at the fence or in the yard (SIGNED)

- **Status:** Signed 2026-12-12. No bank deletion owed (new rule, no D-id maps).

## Context

A carrier can stand in two places that are both legally "at" a town centre: kissing its outer fence from outside, or standing inside its walkable yard. The town centre draws 4x4 but only its 2x2 north-corner core is solid; the other twelve tiles are walkable ground the mask leaves open. Banking today understands only the first half: the delivery test measures the gap from the carrier's centre to the footprint against his own radius plus one step of slack, and the walk aims at a yard-tile centre with an anchor fallback everywhere except the last stretch. The last stretch alone aims at the nearest wall point. The result is three defects in one: far banks license a load past the body's own radius, yard stands refuse a load they should accept, and the approach walks at the top corner of the diamond instead of the nearest wall.

The arrival side is already unified for buildings on targeted and ground clicks: a true disc-tangent kiss on the face-and-rounded-corner pillow, with the mover's radius read from content and the step capped at the speed gate. That gate stays scoped to buildings and to one task; the yard half and the remaining tasks still walk the old path.

## Decision

Discs kiss every impassable on a Move; carriers bank on the outer-edge touch or while standing in the yard, and a Return takes a landing that only touches the fence instead of standing a step short of it.

**Every job arrives at first touch.** Each tick's displacement obeys the speed gate on all tasks, seats included, and no arrival is applied as a position write. Targeted and ground clicks behave the same: a true disc-tangent kiss against the grown face, face band within the mover's own radius plus two tiles of quantisation, corners within the same radius plus the diagonal tolerance. Seating onto a ring is a walked walk-goal on a continuous ring, never a teleport. **The kiss itself stays Move-scoped** (evaluated 2026-12-11, see the rejected option below): other jobs keep the box cut, and the Return's arrival is the bank rather than the touch.

**The radius comes from content.** The mover's own radius is the first radius entry of his unit row at the world's scale, read through the body's own accessor. No arrival, delivery, or aim constant hardcodes it; fixtures pin the mover's own value plus tolerance.

**Any resource uses the same path.** Forest, gold mine, sheep, berry bush, any impassable node and any building answer the same distance question, and no per-resource reach survives. A building answers the touch question per job: a Move kisses the pillow, every other job keeps the box cut - including the Return, whose touching landing is taken so the bank, not the touch, owns the arrival.

**A load banks at the fence or in the yard.** A deposit is valid when the carrier's centre touches the drop building's outer fence — the gap to the footprint within his own radius with no step slack — or when his centre stands on the drop building's own walkable yard. The building's anchor and its impassable core are never required.

**The return walks at the nearest wall.** The return's plan, re-plan, and step aim at the nearest point on the footprint grown by the carrier's own radius, clamped to the wall — not at a yard-tile centre and not at the anchor fallback. The last stretch is not special; the whole walk aims at the wall.

## Considered options

Keep one step of slack on the far-bank test: rejected — the slack licenses a load past the body's own radius, and the quantisation the slack was bought for is owned by the arrival instead: the cut lands the carrier on the wall on the way in, and a landing that only touches the fence is taken rather than stood on.

Keep aiming the return at a yard-tile centre: rejected — a tile centre beside a footprint sits half a tile off the wall, so a carrier aiming at one can never close to his own radius, and the anchor fallback aims at blocked ground.

Unify the touch for every job: evaluated and NOT landed (2026-12-11). Removing the task gate stranded the scenario spearman on the arc outside box contact, where melee never reaches (D142 box-to-box): measured, the enemy town centre kept 2400 of 2400 health while the same walk with the box cut strikes from the adjacent tile. The kiss stays Move-scoped and 0027 keeps its task gate; the Return closes its last step by taking the touch, not by kissing it.

Hardcode the radius in the step or the fixtures: rejected — the radius is content per variant, and a hardcoded number silently re-tunes every body when one row changes.

## Consequences

Carriers touch the drop fence and bank; carriers crossing the yard bank where they stand. Returns bend to the nearest wall point from the first plan, so the top-corner detour and the anchor walk into blocked ground go away — measured, a trip-1 return shortened from 291 to 206 ticks by banking at the near wall instead of detouring to the far one. The far-bank pin, the yard-bank pin, and the wall-aim pin guard the three halves; the speed gate owns every leg of each. The two companion edits land with this record: the no-jump ring record keeps its task gate (evaluated, rejected by measurement above), and the geometric-solver record gains the reachability note that any wall edge is plannable to the mover's own radius (the solver answers Closest beside it, the step closes the rest).

**Stability cases considered.** Yard built over mid-stand: the yard branch reads `tile_walkable`, so a built-over yard tile stops counting — but the carrier's centre is inside the footprint, the gap reads zero, and the fence branch banks him anyway; he then walks out under the start-inside rule. Drop destroyed mid-Return: `find(drop)` misses and the order finishes to Idle on the next tick (unchanged arm). Wall point unplannable: the solver returns `None` only off the map, and the clamped wall point of an on-map building is on it, so the plan always answers; on `Err` the old route stays and the step fallback still walks the wall directly.

## Sign-off checklist (agreement on shape — gates signature)

- [x] Decision states the rule in full sentences: outer-fence touch or yard standing banks, own radius from content, whole return aims at nearest wall point, kiss stays Move-scoped
- [x] Rejected options named with reason (step slack, yard-tile-centre aim, every-job unification, hardcoded radius)
- [x] Consequences + companion amends named (0027 keeps task gate, 0014 gains wall-edge reachability note)
- [x] Owner verdict: sign 2026-12-12
- [x] On sign: MANIFEST row (no bank deletion owed — new rule, no D-id maps), live files regen

## Landing checklist (proof — runs per slice via build-review-loop, gates landing not signature)

- [x] RED fixtures watched failing (town-centre core kiss; outer-fence or yard bank; far bank without slack refused; return aims at nearest wall point, not anchor or top corner)
- [x] GREEN behind the same fixtures, two pins named (drop gap within own radius or yard standing; walk-to kiss face within own radius plus two, corner within diagonal tolerance)
- [x] Full suite green with pre-existing reds only, named
- [x] `cargo clippy --offline --all-targets -- -D warnings` clean, `cargo fmt --check` clean
- [x] Review note with `## Performance` + `## Stability` (`docs/reviews/<date>-<topic>.md`), `make decision-index`

## Status 2026-12-12, signed

Signed shape + landed test-first via build-review-loop (3 rounds, review PASS). Prod: fence-or-yard banking, exact radius, wall-point Return. Tests: `fence_yard` 4/4, `no_pushing` event tail, scenario script freeze pre-first-bank.
