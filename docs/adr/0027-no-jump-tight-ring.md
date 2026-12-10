# ADR 0027: no single-tick jump over a standing body; the stood queue gets seated

- **U-row alias:** U39.
- **Status:** Decided 2026-12-10 by evidence (research note 2026-12-10, seed-7 slivers on this box). Owner sign-off owed.

## Context

Two halves of one defect. A walked meeting ends with the winner stepping through the stopped loser once a fresh-stamp re-plan calls him past, and an arrival at a crowded node is applied as a position write after the movement pass - a teleport of arbitrary length, with the seat's own checks refusing held bodies and blocked tiles but never the path across the face. The window at seed 7 shows the scatter in the unseated tail: the seated ring itself sits at the grown face (box-gap 0.69-0.74 against the 0.70 expectation). The research behind this record pairs the two answers the games pair: a small measured inset on the contact predicate, plus face-adjacency seating that refuses held bodies and blocked tiles.

Two shapes were tried for the seat and measured. A walked seat does not complete: takes grant before the walk lands, the pause locks in crowds, the seat sits inside the walk's own target box, and every lane out of a radial queue crosses a holder - so the walk freezes where the placement separates, and the pile-up rotation it was meant to seat reads 0 of 1,200 against 601 measured. Walked seats are out; the write stays, extended to the stood queue.

## Decision

No step crosses a standing body. A refused move waits in place and retries.

**The step tests the segment, not only the landing.** The movement pass refuses a leg whose segment enters a stopped body's grown box. The past test keeps its stamp and its diagnostics and loses its step: a collider that has not moved since the route was planned is refused like any other standing body, and the answer is the pause and the re-plan round it - and the re-plan answers a refused step, not a touched one. A start strictly inside is a walk-out, not a crossing, and touching the face mid-segment is contact, not entry. The only bodies a step crosses are moving mates - members of one order still moving, which no order forms today, so the exception covers nothing.

**A seat is the game's own placement, and it answers the stood queue too.** The arrival seat keeps its whole shape - nearest face first, along the face by the pair's radii, first round exact and later rounds jittered outward only, refusing held bodies and blocked tiles, uniform across every resource kind - and it fires for a man at the node or for a man refused at a holder ring whose crowd is taking there. The second man steps to the next free spot rather than filing behind the first for the match; a bump mid-route belongs to the walk and the retarget, never to a placement. The overlap budget stays what the games show: the face stands exact, the gather-action scale stays per-site, and no tuned constant enters.

**One retarget rhythm.** The refused-queue probe and the all-held wait probe answer on the same bounded grid - forty refused ticks, then the neighbourhood is searched on a tick of the shared rhythm, whichever path the arrival took to the queue. The bound the pins protect is the count, not the path.

**A brimming carrier is the take arm's, not the queue's.** With a full load the take arm owns him, so neither the refused-queue count nor the all-held wait answers him; he stands with his order where the ring stopped him.

## Considered options

Walk every seat: rejected - measured out (see Context); exact seating does not survive the walk, and the rotation it strands reads 0 against 601.

Keep the past walk-through for the no-room corridor: rejected - the measured swap completes at exact touch with seven re-plans and never goes strictly inside, so the corridor answers without the ghost, and the stand, pause and re-plan loop owns the lane where no bend exists.

Keep two retarget phases: rejected - the ghost path that set the wait arm's phase is gone, and two grids for one neighbourhood search is untidy; one grid keeps the pin's exact form.

## Consequences

Crowded arrivals separate onto faces as before, with the stood queue seated instead of filed. Corridor meetings answer with pause and re-plan, never with a step through the rester. Queues retarget on one rhythm; full carriers hold. The past stamp keeps stamping every re-plan, and the freshness diagnostics keep reading it.

## Sign-off checklist

- [x] RED fixtures watched failing (max-step teleport 2,896 raw vs 800 step; corridor never-inside holds throughout; crossing form guards the walk)
- [ ] Full suite green with pre-existing reds only, named
- [ ] `cargo clippy --offline --all-targets -- -D warnings` clean, `cargo fmt --check` clean
- [ ] Review note with Performance + Stability (`docs/reviews/2026-12-10-no-jump.md`)
- [ ] Owner verdict: sign
- [ ] On sign: MANIFEST row 0027, `make decision-index`, regen live files

## Status 2026-12-10, decided by evidence (U39)

Research verdict 2026-12-10 (`docs/prior-art.md`): inset plus stand-next-to-each-other - the overlap budget is the measured inset or zero, and the ring is face-adjacency seating refused against held bodies. Slivers on this box: seated crews at box-gap 0.69-0.74, zero strictly-inside same-node pairs, the scatter all in the unseated tail. Implementation lands the queue extension, the single rhythm and the carrier guard test-first, with the walk's no-jump guard and replan quieting behind the same fixtures. Awaiting the suite A/B and the owner sign-off.
