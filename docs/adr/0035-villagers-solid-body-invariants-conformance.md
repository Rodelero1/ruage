# ADR 0035 — villagers are solid, body rules are asked of the body, and the original's pathing rules stay a separate conformance set

- **D-id aliases (temporary, header only):** D236, D242, D247, D248, D250.
- **Status:** Signed 2026-12-16 on the owner's explicit instruction ("sign 0035 and implement", farm spot cycle via build-review-loop), as amended (farm exception: three fixed spots, walked in loop order). Docs sign-off stands on the crosscheck below. The farm spot-cycle implementation owed in Consequences LANDED 2026-12-17 via build-review-loop (build Muse Ember 1.1 / review DeepSeek 4.1 Flash, agreement round 4) — mechanics and measurements in Consequences and `docs/reviews/2026-12-17-farm-spot-cycle.md`.

## Context

One November week produced this whole group: the owner reported villagers walking through each other; two sets of four never-skip invariants landed days apart; the wholesale adoption of the original's pathing answers was measured half by half and refused where it starved the match; and the original's own pathing rules were pinned as a separate set that disagrees on purpose. Later records landed the refined forms — soldiers-only exemption, press-in crowds, a solver that sees bodies, a narrowed past stamp. This draft keeps the live end-state and names what was refused, superseded or closed.

## Decision

**Villagers are solid**

- Villagers, trade carts and fishing ships are in no formation and are never mates: each takes its own path and reroutes round the others, never through them and never pushing them. The walk-over exemption belongs to moving soldier mates only; a stopped mate blocks like anyone else.
- An encounter may reach contact and may never get deeper: the press floor governs (a landing that presses deeper inside a live body than the step started is refused; holding contact is taken), and a body in the way may be planned round even inside the goal's own tile.

**Crowds at work**

- There is no seat book and no ring to re-lay. Gatherers press in to the node's box and take from contact; a newcomer never reseats, re-deals or nudges a man already taking from the node — the arrival seat arranges only men who have not started yet. A man refused his place counts refusals, then re-targets the same kind nearby or stands down; nobody is ever shoved.
- A gatherer aims at walkable ground beside the node, never at the node's own blocked tile. A load banks at the footprint's grown wall point (the footprint grown by the carrier's radius), because a tile centre beside a footprint is half a tile from it.

**The adoption measurement stands refused as built**

- Deleting the step-into-a-resting-body arm alone deadlocks lanes, and deleting the re-plan's met-body avoid set alone costs the match entities and re-paths. Both deletions stand refused as built. Their live refined forms are the adopted rules restated in their own records: the past stamp classifies without licensing a crossing, standing bodies are re-read per search, and the solver's legs certify against bodies — a route goes round a standing man because the plan saw him, not because it remembered meeting him.

**The eight invariants are test law**

Never skipped, never ignored, each asked of the *body* (its circle/box against the thing), never of the tile its centre is in:

1. Two units never close into one body: an encounter never ends deeper than contact.
2. A gathering villager stands within half a diameter of the node.
3. A villager drops a load only within half a diameter of the drop site.
4. A villager who is gathering does not move — except on a farm: gathering food from a farm, the villager cycles three fixed work spots inside the farm's 3×3 plot (a centred work zone: two spots on the left, one at right-middle, stepped in loop order), tilling at a spot for roughly 1–2 food before stepping to the next. The farm itself is walkable ground for everyone, farmer included. Full carry breaks the loop for the drop-off trip; on return the cycle resumes. Any other gathering movement — leaving the plot mid-gather, or moving while gathering anything else — fails.
5. No unit's body crosses a resource tile that has not been depleted yet.
6. No unit's body crosses a building under construction or a finished building — except a farm (a floor) and the walkable part of a town centre.
7. A farm is constructed only from inside its plot (the whole circle within the plot, at least half a diameter inside).
8. Technology unavailable at the current age never shows: prerequisites are asked before building requirements, so the refusal that hides the button is the age gate, while the next age keeps its greyed, actionable refusal.

A new rule arrives with its source and its sentence. A rule the engine does not keep is named as a finding on the engine, never parked in an ignored test. Any claim of the shape "a body may never be inside X" is answered about the body in integer clearance, never about an adjacent tile.

**The original's rules live apart, in a conformance set**

- The original's pathfinding and obstacle rules are asserted against this engine's planners in their own workspace with their own command, excluded from the engine workspace and absent from the pre-commit gate. One rule per test, the source named in the test.
- A rule the game keeps and this engine does not is ignored *with its reason and its decision* — the ignored list is the register of divergence, printed on request, never asserted green and never left red in the gate. A defect the set finds in this engine's own code is filed the same way, with the number that proves it, and fixed in its own slice.
- The set is read for behaviour and cited by module, never transcribed; a claim enters the conformance table only where the masks, the node layout or a first-party source agrees.

## Evidence

- **Owner rulings:** villagers must reroute and never push another villager away (2026-11-16); the second four rules verbatim — body crossing an undepleted resource, body crossing a building (farm and walkable town-centre part excepted), farm construction from inside the plot, unavailable technology showing — each to be added as tests never skipped or ignored (2026-11-16); a villager is never nudged from the place he is working at; farm exception amended 2026-12-16 — a villager gathering food from a farm cycles three fixed work spots inside the plot's centred work zone (owner-supplied diagram, `graph.png`: two spots left, one right-middle, looped in order), tilling roughly 1–2 food (2–4 s) per spot before stepping to the next, the switch driven in the original by draining the spot against the farm's own generation (0.4 food/s into a buffer capped at 15, against a generic farmer's 0.53 food/s tilling; a full carry of 10 at base breaks the loop for a straight drop-off trip to the nearest drop site's edge and resumes it on return); the wiki's farm trivia corroborates the centred walking square (a 2×2 square that avoided one corner's edges before the centring change).
- **Measured at adoption:** narrowing the exemption to soldiers *without* the near-goal body re-plan starved the match (149 → 139 entities, re-paths 432 → 1,401, ground re-paths 342 → 1,379); with the guard found and fixed the same narrowing gained entities (149 → 155, +2.7% wall) because crowds route instead of deadlocking. Both adoption deletions measured separately and reverted: rest-step deletion deadlocked a two-soldier lane; avoid-set deletion cost 155 → 143 entities and 380 → 649 re-paths. Seat dealing left a woodcutter pressed at his node's blocked tile for 400,000 ticks with the bank stuck at 890 of 900; aiming beside the node restored the fixture to 22 s. The body-clearance fixes decided an acceptance match at tick 2,381 s where the control ran undecided.
- **Adjacent sources:** the formations documentation putting villagers, trade carts and fishing ships in no formation; the decompilation's zone modules for conformance *shape only*, its numbers never carried (its addresses are not this game's), behaviour read and cited by module.
- **In-tree witnesses, read 2026-12-16:** soldiers-only mate stamping at `crates/sim/src/world/step.rs:171-206`; the arrival seat that never reseats a taking man at `crates/sim/src/lib.rs:3524,3551-3555`; wall point and footprint gap at `crates/sim/src/lib.rs:5039,5063`; the eight invariants by name in `crates/sim/tests/invariants.rs` (seven) and `crates/sim/tests/card_age.rs` (the eighth), prerequisites-first at `crates/sim/src/world/research.rs:14,79`; the one-plan walk goal at `crates/sim/src/lib.rs:2473-2484` (the conformance set's one-step nearest-point finding closed by answering from the single plan); the conformance workspace at `crates/conformance/Cargo.toml` run by `Makefile:72-76`, excluded from the root workspace, absent from `.githooks/pre-commit`.
- **Crosscheck corrections at this draft:** the walk-through specification's two refused fixes (soldiers-only narrowing without the near-goal re-plan; post-step separation) were both measured starvation paths — the landed mechanism is the guard plus body-aware re-planning above. Seat dealing and ring re-lay are retired machinery; the never-reseat principle survives inside the arrival seat. No code change is owed for any correction.

## Consequences

- **Retired, recorded here so they stay retired:** the same-tick exemption for villagers (soldiers only now); ring dealing and re-lay mechanics (press-in plus the arrival seat govern); both adoption deletions as built (rest-step deletion alone, avoid-set deletion alone); tile-adjacency answers for work and site-clearance (body clearance governs both); the one-step nearest-point search the conformance set filed at landing (closed by the one-plan walk goal).
- **Open, named:** the conformance set's ignored register stays a register — each entry carries its reason and decision and closes only by a slice that changes the engine's answer. The acceptance queue's entity floor (at or above 155) was already questioned at adoption when a decided match read lower than an undecided one; whether the floor describes a contested match or wants restating is the owner's to settle, recorded here unsettled rather than smoothed.
- **Process kept:** a conformance disagreement must never be weakened into the gate to make a commit green; the gate stays the engine's own tests, and divergence stays visible where it can be read.
- **Farm exception, engine status:** farm tiles are walkable floor in this engine (the farm's footprint mask is all open cells, no ground change was owed), and the spot cycle LANDED 2026-12-17 via build-review-loop, agreement round 4 (review note `2026-12-17-farm-spot-cycle.md`): spot-cycle state in the gather task (`spot`, `spot_food`, and the planner-certified `stance` recorded at order/advance/resume/replan; `Return` carries the spot index), three fixed spots at footprint eighths `(3/8,3/8)`, `(3/8,5/8)`, `(5/8,1/2)`, switching after 2 whole food taken at a spot (`FARM_SPOT_FOOD`), taking only while settled within one step of stance (paused between spots); the invariant fixture bounds farm gatherers to the plot, farmer-scoped, requiring two distinct spot zones after his own first take. Measured on the kept probe (`crates/sim/examples/farm_probe.rs`, seed 7): HEAD first food 78 ticks and never fills in 60,000 (the beside-farm freeze behind six baseline failures); landed diff first 63, full carry 585, deposit 627. Old saves refuse to load (no serde default on the new task fields, per the snapshot doctrine). The original's buffer-and-regrowth economy (0.4/s generation, 15 cap) remains a separate decision, not implemented — no economy drift demand was measured that pulls it in.

## Sign-off checklist

- [x] Owner verdict (sign / amend / rework): signed 2026-12-16 on the owner's explicit instruction, as amended (farm exception).
- [x] Crosscheck against live code (2026-12-16): the corrections in Evidence were found and folded in; every Decision bullet carries a file witness read this slice.
- [x] No implementation slice for the signed assessment itself: every correction the crosscheck forced was a mechanism already replaced in code by a later signed record. The one exception — the farm spot cycle named in Consequences — landed 2026-12-17 via build-review-loop, agreement round 4.
- [x] On sign: `MANIFEST.md` rows to Signed and the pending ranges narrowed; five bank rows deleted under the delete-on-signoff rule, their areas entries removed with them; `make decision-index`; live files regenerated clean. (A sixth group member was already migrated by an earlier record and is not re-claimed here — see the manifest.)
- [x] On sign: a fresh sign-off review note with `## Performance` and `## Stability` rides the signing commit (`docs/reviews/2026-12-16-0035-signing.md`).
