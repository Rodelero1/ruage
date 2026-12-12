# ADR 0030: construction and repair seating — walked ring, fence-kiss vs yard, foundation flip and flee, farm exception (SIGNED)

- **Status:** Signed 2026-12-12. No bank deletion owed (new rule, no D-id maps).

## Context

Builders arrive at a site the build arm already gates: a non-farm builder works only from outside the footprint, a farm builder works from inside the plot, and the site-clear gate refuses the first stroke while any body stands on a non-farm footprint. A foundation nobody has touched is walkable ground; the first stroke turns its solid tiles blocking. The arrival side is already unified for buildings on targeted and ground clicks as a true disc-tangent kiss on the face-and-rounded-corner pillow with the mover's radius from content, and that kiss stays scoped to Move: other jobs keep their own arrival, and the Return banks rather than kissing. There is no repair job yet, no ring seats for builders, and no sticky-seat rule; crowded sites press by walking at the anchor and orbiting it.

The seating half is already settled elsewhere: no step crosses a standing body, a refused move waits and retries, every tick's displacement obeys the speed gate on all tasks, and no arrival is a position write. A seat is a walked walk-goal on a continuous ring at the node's radius grown by the man's own radius, refused only when a body holds it or its tile is blocked, with a bounded retarget rhythm and an idle wait where no seat is free.

## Decision

Every job arrives at first touch. Each tick's displacement obeys the speed gate on all tasks, seats included, and no arrival is applied as a position write. Seating onto a ring is a walked walk-goal on a continuous ring, never a teleport.

The touch kiss stays Move-scoped. Targeted and ground clicks kiss the pillow on a Move; every other job keeps its own arrival cut. The Return's arrival is the bank, not the touch.

A builder's posture is the fence or the yard read through his own body. A construction tick on a non-farm site counts only while the builder's centre kisses the outer fence from outside — the gap to the footprint within his own radius with no step of slack, never standing on the footprint. A repair tick counts while the builder kisses the fence from outside or stands on the drop building's own walkable ground. Only the town centre carries walkable yard today; every other building banks repairs at the fence alone.

Foundations start as walkable ghosts. Until the first work attempt a foundation blocks nothing and bodies cross it. The first work attempt flips the ground solid and inert until completion: the solid tiles block, the site holds no walk, and nothing stands on it by construction because the clear gate passed on that tick.

Occupants are walked off, not ejected. When the flip lands on friendlies, neutrals, or animals standing on the new solid ground, each is walked-fled to the nearest outside tile and then idles. Enemies are unaffected and hold the site up by standing on it.

An obstructed non-farm foundation pauses, never cancels. While any enemy body, or any un-fled body, stands on or overlaps the solid footprint, no work tick accrues, the site waits, one error reports the stall per clear-to-obstructed onset, work auto-resumes when the ground is clear, and the site is never auto-cancelled for standing on.

Farms are the exception. Farm build, farm repair, and farm gather all seat on top of the plot: the builder stands inside the plot by his own radius, no flee is asked, and the obstruction rule does not apply. Many hands may construct one farm at once, one hand gathers it, and extras wait at the kiss.

Seats are sticky with a closest-reachable fallback. Build and repair orders take their seats at order time against the positions then held; the first arrival takes the spot and latecomers stand round on the ring. A far seat is many steps; a blocked walk re-seats against the new positions, and where no seat is free the wait arm owns the overlap. On completion the builder idles in place.

## Considered options

Place every seat: rejected — a position write is a jump license of arbitrary length against the speed gate, and no destination check validates the path the step never walked.

Unify the touch for every job: evaluated and NOT landed — removing the task gate stranded the scenario spearman on the arc outside box contact where melee never reaches, so the kiss stays Move-scoped and the bank owns the Return's arrival.

Bank construction from the yard for every building: rejected — only the town centre carries walkable yard today, and a yard stand on a building with no walkable ground is a stand inside a wall.

Work construction from on top of a non-farm site: rejected — the reach term reads zero on the footprint while the disc overlaps the edge, and the first stroke would raise the wall through the builder's own body.

Auto-cancel an obstructed foundation: rejected — standing on a site is a tactic the defender chose, and the answer is a pause with one error and an auto-resume, not a refund the holder never asked for.

Flee enemies with the rest: rejected — an enemy has no reason to leave, so it stalls the site until it moves or dies, which is accepted as a tactic.

Apply the obstruction rule to farms: rejected — the farm gate never applies by design, the builder seeds the plot under his own feet, and nothing is held up by standing on it.

Hardcode the radius in the step or the fixtures: rejected — the radius is content per variant, and a hardcoded number silently re-tunes every body when one row changes.

## Consequences

Non-farm construction ticks only from the outside fence-kiss; repair ticks from the kiss or the walkable yard; farms tick from on top. Foundations flip walkable-to-solid on the first work attempt, occupants walk-flee then idle, enemies hold the site up. Obstructed sites pause with one error per onset, resume when clear, never auto-cancel. Seats are assigned at order time, stick, fall back to closest-reachable, and idle in place on completion. The speed gate owns every leg of every seat.

## Sign-off checklist (agreement on shape — gates signature)

- [x] Decision states the rule in full sentences: walked ring, fence-kiss vs yard, flip and flee, pause with one error, farm on-top, sticky seats with fallback, idle in place
- [x] Rejected options named with reason (placement, every-job touch, yard for all, on-top non-farm work, auto-cancel, enemy flee, farm obstruction, hardcoded radius)
- [x] Consequences named (kiss-only construct, kiss-or-yard repair, flip, pause-resume, farm exception, sticky seats)
- [x] Owner verdict: sign 2026-12-12
- [x] On sign: no MANIFEST row and no bank deletion (new rule, no D-id maps), live files regen where touched

## Landing checklist (proof — runs per slice via build-review-loop, gates landing not signature)

- [ ] RED fixtures watched failing (ring kiss construct; yard repair; flip + walked flee then idle; obstruction pause + single error + auto-resume, never cancel; farm on-top + single gatherer with extras at kiss)
- [ ] GREEN behind the same fixtures, speed gate held every tick including seats
- [ ] Full suite green with pre-existing reds only, named
- [ ] `cargo clippy --offline --all-targets -- -D warnings` clean, `cargo fmt --check` clean
- [ ] Review note with `## Performance` + `## Stability` (`docs/reviews/<date>-<topic>.md`), `make decision-index`, `make review-index`

## Status 2026-12-12, signed

Signed shape; implementation parked until the owner requests it, then lands test-first via build-review-loop, one slice at a time.
