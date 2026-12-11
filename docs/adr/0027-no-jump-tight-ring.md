# ADR 0027: no jumps, walked ring seating (signed 2026-12-10, amended 2026-12-11)

- **U-row alias:** U39.
- **Status:** Signed 2026-12-10. Landing `ced5463` (no-jump guard + stood-queue seats + one rhythm + carrier guard, plus the U40 scoped wall pin below). Amendment 2026-12-11: placement removed; seats are walked walk-goals on a continuous ring. No production lines change with this record edit; the code slice lands separately test-first.

**Amendment 2026-12-11:** Rule 2 placement is the jump license and is deleted. No `entity.position` write answers an arrival. A seat is a walk goal carried by the route over the coming ticks, never a one-tick teleport. The old walked-seat 0-vs-601 number does not save the placement; it is void and is re-measured on this tree.

## Context

Two halves of one defect. A walked meeting ends with the winner stepping through the stopped loser once a fresh-stamp re-plan calls him past, and an arrival at a crowded node is applied as a position write after the movement pass - a teleport of arbitrary length, with the seat's own checks refusing held bodies and blocked tiles but never the path across the face. The seat-7 probe shows the license: a seated man covers 2,896 raw in the seat tick against an 800 step. The window at seed 7 shows the scatter in the unseated tail: the seated ring itself sits at the grown face (box-gap 0.69-0.74 against the 0.70 expectation). The research behind this record pairs the two answers the games pair: a small measured inset on the contact predicate, plus stand-next-to-each-other seating that refuses held bodies and blocked tiles.

Two shapes were tried for the seat and measured. The placement shape separates and the walk shape freezes in crowds, and the pile-up rotation number that chose between them (0 of 1,200 walked against 601 placed) is void: it measured a walk that granted the take before landing, locked the pause in crowds, sat inside the walk's own target box, and crossed a holder on every lane out - not a seat carried as a walk goal past the contact guard. Neither number survives; the placement write does not survive either, because no destination check licenses a path the step never walked.

## Decision

No step crosses a standing body. A refused move waits in place and retries. Every tick's displacement obeys the speed gate, all tasks.

**The step tests the segment, not only the landing.** The movement pass refuses a leg whose segment enters a stopped body's grown box. The past test keeps its stamp and its diagnostics and loses its step: a collider that has not moved since the route was planned is refused like any other standing body, and the answer is the pause and the re-plan round it - and the re-plan answers a refused step, not a touched one. A start strictly inside is a walk-out, not a crossing, and touching the face mid-segment is contact, not entry. The only bodies a step crosses are moving mates - members of one order still moving, which no order forms today, so the exception covers nothing.

**A seat is walked, not placed.** No position write answers an arrival. A seat is a walk goal for a man refused at a holder ring who has not yet arrived himself: the route carries him there over the coming ticks through the normal walk - refusal, pause, and re-plan round - and the step gate above owns every leg of it. Men at the node work where they stand; touching takes are legal and overlap never lands, so seating them would preempt work for a walk and deadlock the pair. The ring is continuous at the node's radius grown by the man's own ninety-five percent, any angle, corners allowed. A candidate is refused only when a body holds it or its tile is blocked. A far seat is many steps; a blocked walk re-seats against the new positions, and where no seat is free the wait arm below owns the overlap fallback. The overlap budget stays what the games show: the face stands exact, the gather-action scale stays per-site, and no tuned constant enters.

**One retarget rhythm.** The refused-queue probe and the all-held wait probe answer on the same bounded grid - forty refused ticks, then the neighbourhood is searched on a tick of the shared rhythm, whichever path the arrival took to the queue. The bound the pins protect is the count, not the path.

**A brimming carrier is the take arm's, not the queue's.** With a full load the take arm owns him, so neither the refused-queue count nor the all-held wait answers him; he stands with his order where the ring stopped him.

## Considered options

Place every seat: rejected - the seat write is a jump license (2,896 raw in one tick against an 800 step); a destination check never validates the path the step did not walk.

Walk every seat with the old take-first shape: rejected - the 0-vs-601 number measured a walk that granted before landing and crossed holders on every lane; it does not decide a walk goal carried past the contact guard and is re-measured here.

Keep the past walk-through for the no-room corridor: rejected - the measured swap completes at exact touch with seven re-plans and never goes strictly inside, so the corridor answers without the ghost, and the stand, pause and re-plan loop owns the lane where no bend exists.

Keep two retarget phases: rejected - the ghost path that set the wait arm's phase is gone, and two grids for one neighbourhood search is untidy; one grid keeps the pin's exact form.

## Consequences

At-node arrivals work where they stand, even touching; the stood queue (refused short of the node) seats onto the ring by walking instead of filing behind. Corridor meetings answer with pause and re-plan, never with a step through the rester. Queues retarget on one rhythm; full carriers hold. The past stamp keeps stamping every re-plan, and the freshness diagnostics keep reading it. The old 0-vs-601 walked-seat number is void; the re-measure owns the ring. The take-gate pair (two villagers, one wood, tree emptied, banked one) is the deadlock pin: seating must never preempt fell or take.

## Sign-off checklist

- [x] RED fixtures watched failing (max-step teleport 2,896 raw vs 800 step; corridor never-inside holds throughout; crossing form guards the walk)
- [x] Full suite green with pre-existing reds only, named (`ced5463`; `--no-fail-fast` 7 pre-existing reds only — east-house click, crowd_ordered, crowd_stands_round, contact_needs_one, higher_id_pauses, Town-Watch x2; wall pin green again via the U40 scoping below)
- [x] `cargo clippy --offline -p ruage-sim --all-targets -- -D warnings` clean, `cargo fmt --check` clean (full-workspace clippy needs network for `itoa` on this box; scoped run is the gate)
- [x] Review note with Performance + Stability (`docs/reviews/2026-12-10-no-jump-u40.md`)
- [x] Owner verdict: sign 2026-12-10 (U39 + U40 option A, follow DE)
- [x] On sign: MANIFEST row 0027, `make decision-index`, regen live files
- [x] Amendment 2026-12-11: RED speed-cap watched failing (`dist <= speed/tick_rate` every tick, all tasks incl. seats), GREEN after placement write removed
- [x] Amendment 2026-12-11: full suite green with pre-existing reds only, named; clippy + fmt clean; review note with Performance + Stability; `make decision-index`

## Status 2026-12-10, signed (U39 landed, U40 scoped pin landed with it)

Research verdict 2026-12-10 (`docs/prior-art.md`): inset plus stand-next-to-each-other - the overlap budget is the measured inset or zero, and the ring is face-adjacency seating refused against held bodies. Slivers on this box: seated crews at box-gap 0.69-0.74, zero strictly-inside same-node pairs, the scatter all in the unseated tail. Implementation lands the queue extension, the single rhythm and the carrier guard test-first, with the walk's no-jump guard and replan quieting behind the same fixtures. Landing `ced5463`, suite back to the 7 pre-existing reds, review `docs/reviews/2026-12-10-no-jump-u40.md`.

## Status 2026-12-11, amendment signed (no jumps, walked ring seating)

Placement write deleted; seats are walked walk-goals on the continuous ring. Landing `5c04c18` + `8b3300c`, suite back to the 7 pre-existing reds, 0 new; review `docs/reviews/2026-12-11-no-jump-walked-ring.md`.

Landing amendment (U40, owner verdict Follow DE 2026-12-10, option A): the wall pin (`no_unit_ever_stands_with_its_body_inside_a_wall`, D176) measures `body_clearance_unworked` - clearance against every blocked tile except the man's own gather-node tile, which the ruled seat stands 200 raw inside by design (U31/U34). `body_clearance` itself is untouched; building, eviction and foundation pins stay strict.
