# ADR 0034 — constant speed, and collisions settled by clock and contact

- **D-id aliases (temporary, header only):** D206, D210, D210b, D211, D212, D213.
- **Status:** Draft, unsigned — owner verdict owed. Correction 2026-12-16: an earlier same-day commit signed this record on the orchestrator's inference from the owner's group-selection message; no owner sign verdict for this record exists. The signature claim is struck here, the six bank rows and areas entries were restored byte-identical, and the manifest rows read Draft. Docs-only assessment stands: no implementation slice owed — every correction the crosscheck forced was a mechanism already replaced in code by a later signed record, so this file states the live end-state and retires the early mechanisms by name, pending the owner's sign / amend / rework.

## Context

One November batch settled speed and collision together, because a single per-body tick stamp fed both the "already accounted for" test and the set of bodies a search must plan round. Later records replaced the pause values, the body shape in the search, and the absolute no-clamp step clause. This record keeps the rules that still govern and names what was retired.

## Decision

**Speed**

- Speed is constant. Per-tick displacement is the dat speed divided by the tick rate, exactly, from the first tick to the last — no acceleration, deceleration or ramp under normal conditions, and no tolerance restated anywhere to absorb one.
- The only speed variation ever permitted is formation movement, and it belongs to the formation, not to a unit's speed: a formation proceeds at the speed of its slowest unit, every member at that speed. Formation movement is not implemented yet, so today no unit's speed varies for any reason; when it lands it lands as one formation speed — the slowest member's dat speed over the tick rate — never as per-unit acceleration.

**Clock: pause and past**

- The loser of a meeting — the higher handle — stands for a fixed pause: two ticks against an ally, ten against anyone else at the twenty-hertz tick, drawn from the tick duration, never from a random band. First write wins per body per tick; a fresh collision redraws the pause with no already-paused guard; and the pause is a timer, ticking down even when the decided step is zero.
- A collider is *past* when he has not moved since the mover's route was planned: route creation tick at or after his last-moved tick. The stamp classifies him as already accounted for at plan time. It no longer licenses a step through him (see Press below).
- There is no pushing, sliding, making room, or halving a step to fit. A meeting is answered by the pause and by re-planning round the met body's grown box; the younger walks round, the older continues.

**Press: refused deeper, taken at contact**

- There is one walk and one collision rule for every task. A landing is refused only when it presses *deeper* inside a live, non-ignored body than the step started: holding contact, sliding out, stepping onto the face, and walking out from inside are all taken steps. Touching collides. A settled pair keeps the sum of their own radii: the mover stops at contact, the younger arrival re-plans round, the older continues.
- No step crosses a standing body, past or not: the segment is tested, not only the landing, and a stopped collider — a stopped mate included — blocks like any other. The only bodies a step crosses are moving mates. Where no room round exists, the kept route and the past stamp let the winner proceed past the paused loser instead of deadlocking: the corridor exception is the game's answer to a one-tile meeting, scoped to exactly that no-room case.

**Standing bodies in the search**

- Every search rebuilds its own obstacle list; nothing about standing bodies is ever written into the shared grid. A body is an obstacle unless it is verifiably moving: it stepped on the previous tick and has stepped at least once since it appeared. A body that just stopped still reads as moving for one tick (plans compute before the movement pass; the cost is a wasted re-plan, never a walk-through), and a body that has never stepped since it appeared stays an obstacle. The mover himself is skipped by id, and only by id.
- Clearance is exact and nothing else: the other body's own box grown by the mover's reach on each axis. No whole-tile fallback when a radius sum is zero, no margin added on top. A goal a body stands on is still approached as close as the ground allows.

**Body shape in the search**

- Bodies enter the search as boxes — their own half-extents grown by the mover's reach on each axis — and the solver grows terrain and bodies into one set and certifies every leg against them, so a search bends round a body inside a single tile and a body-only neighbourhood routes round the stander with no terrain rectangles at all. Touching a grown face is clear to the solver.

**A search that starts inside a body**

- The walk steps out first: to the nearest corner of the box it stands in that is itself a hold — never strictly inside another box — with the merged shape's ring as fallback when every own corner is covered. If the exit point is still inside a grown box, the answer is closest-at-the-start. A free point on the far side of a body the start is inside is a destination, not a start: the walk never begins by crossing the man it is standing in.

**The last-moved stamp**

- `last_moved` is the tick a body last *moved* — stamped only where a decided non-zero step is taken, at one choke point in the movers loop — or the tick it came into being: every construction site (spawn, training, seeding, orders, projectiles) initialises it to the birth tick. Zero steps, pauses and idles never stamp it. Two readers depend on that one definition: the past test above and the standing-body sets. A body that has never moved (`last_moved` equal to its birth tick) is an obstacle until its first step.

## Evidence

- **Owner rulings:** units do not accelerate or decelerate under normal conditions, and formation maintenance is the only speed adjustment (2026-11-14, withdrawing the same sitting's "add acceleration"); formation speed was amended 2026-12-16 — a formation proceeds at the speed of its slowest unit, replacing the November catch-up wording — and formation movement is not implemented yet (the only "formation" in code today is the moving-mates walk-over exemption); the press floor — stop at contact, younger round, older continues (2026-12-07); fixed ally/other pauses and inclusive contact ruled 2026-11-30/12-01 and landed test-first, replacing the drawn band read from the older binary.
- **Original game, read at adoption:** the only radius retraction's result is discarded at the movement site and the position setter clamps against the map border alone; the collision block drops a collider older than the route; the per-search obstacle insert takes bodies not on the ignore list at zero velocity; the low-level search re-seeds an inside start by twice its radius. The newer game's readings that replaced the older values (fixed pauses, per-site growth) are recorded in their own signed records and restated above.
- **Measured at adoption:** fixing `last_moved` so stopped bodies stopped stamping every tick took acceptance-match re-plans from 765 to 380 and body re-plans from 446 to 121 at the same wall-clock — the earlier 2.3x cost of planning round standers was measured with the stamp broken and is not a price of this rule. A disc is strictly smaller than the box of the same half-extent and mis-took 4,741 of 218,920 body-steps (2.17%) in an acceptance match; that measurement is why the shape below is a box. Starting a walk across a man the mover stands inside measured worse than doing nothing (3,702 raw against an 8,000 reach).
- **In-tree witnesses, read 2026-12-16:** speed division at `crates/sim/src/world/step.rs:703,1355,1662` and `crates/sim/src/lib.rs:4430`; pause constants at `crates/sim/src/lib.rs:69,72`, applied at `crates/sim/src/world/motion.rs:203-212`, ticking at `crates/sim/src/world/motion.rs:75-78`; past test at `crates/sim/src/lib.rs:3658-3667`; press floor at `crates/sim/src/world/motion.rs:824-851` and the standing-crossing refusal at `crates/sim/src/world/motion.rs:866-874`; per-search standers at `crates/sim/src/lib.rs:2085-2149`; grown-box clearance at `crates/sim/src/ground.rs:23-41` and the unified grown set at `crates/sim/src/geometry.rs:541-549`; start-inside exit at `crates/sim/src/geometry.rs:555-609`; sole stamp site at `crates/sim/src/world/motion.rs:178` with birth-tick initialisation at `crates/sim/src/lib.rs:2800`, `crates/sim/src/world/seed.rs:312`, `crates/sim/src/world/train.rs:256`, `crates/sim/src/world/orders.rs:262`, `crates/sim/src/world/battle.rs:466`.
- **Crosscheck corrections at this sign-off:** five early clauses were found already superseded or absent in live code — the absolute no-clamp step rule, the drawn pause band, disc-plus-octagon body geometry, the twice-clearance ring re-seed, and the past stamp's licence to step through a standing body. The Decision above states the live end-state for each; retirements are listed in Consequences. No code change is owed for any of them.

## Consequences

- **Retired, recorded here so they stay retired:** refusing no landing merely for ending inside a body (the depth-relative press floor governs instead); the drawn pause band (fixed durations); discs with octagon shoulders in the search (grown boxes); the twice-clearance ring re-seed (nearest corner hold on the box's own corners); the past test as a step-through licence (stamp and classification kept, crossing refused, corridor exception scoped above).
- **Open, named:** the original's acceleration plumbing stays unexplained — neither claimed nor refuted. What settles it is a recording: one unit's per-tick displacement traced across a start and a stop, looking for the ramp. Until then, constant speed is the owner's ruled model and the plumbing is a register row, not a fact either way.
- **Open divergence kept deliberate:** the solver threads a grown face (touching is clear) while the step collides on touch. A certified leg can therefore run exactly along a face the step would refuse to deepen into; each half comments its own rule and neither is "fixed" toward the other.
- **Stale pin, named:** a crowd fixture still asserts that villagers of one order press *inside* the reach their footprints need — the behaviour the press floor replaced. It is a pre-existing red belonging to the crowd row, recorded here so this record is not mistaken for its cause; the live rule above is what the step implements.
- The 2.3x acceptance cost once charged to planning round standing men belonged to the broken stamp, not to this rule; planning round a stander is cheaper than colliding with him and re-planning after.

## Sign-off checklist

- [ ] Owner verdict (sign / amend / rework): owed. Correction: a checked verdict line stood here from an earlier same-day commit, entered on the orchestrator's inference rather than any owner message (the owner selected this group; he did not sign this record). Struck the same day at the owner's correction. Sign only on an explicit owner verdict.
- [x] Crosscheck against live code (2026-12-16): the five corrections in Evidence were found and folded in; every Decision bullet carries a file witness read this slice.
- [x] No implementation slice: docs-only assessment under the loop's docs-only exclusion — no behaviour change, no probe owed.
- [ ] `MANIFEST.md`: the six alias rows presently read Draft (unsigned); on sign they become Signed and the pending range narrows accordingly.
- [ ] On sign: six bank rows deleted under the delete-on-signoff rule, their areas entries removed with them; `make decision-index`; live files regenerated clean.
- [ ] On sign: a fresh sign-off review note with `## Performance` and `## Stability` rides the signing commit. (The earlier struck commit's note, `docs/reviews/2026-12-16-0034-signoff.md`, is superseded by `docs/reviews/2026-12-16-0034-strike-to-draft.md`.)
