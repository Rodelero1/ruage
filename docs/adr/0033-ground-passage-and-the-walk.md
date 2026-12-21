# ADR 0033 — ground, passage, and the walk

- **D-id aliases (temporary, header only):** D53, D84, D98, D98a, D102, D109, D110, D113, D114, D117, D127, D131, D132, D134, D135, D143, D158.
- **Status:** Signed 2026-12-16 at the owner's instruction. Docs-only sign-off: no implementation slice owed — every correction the crosscheck forced was a mechanism already replaced in code by a later signed record, so this file states the live end-state and retires the early mechanisms by name.
- **Amendment 2026-12-21 (terminology only, owner instruction):** an order names a spot, not a tile (the game does not set a location by tile) — destination phrasing corrected throughout to ordered spot / destination centre; no rule changed, no re-verdict. Genuine tile uses (a tree's tile, terrain tiles, tile search, the tile-centre function) unchanged.

## Context

Early movement work settled what ground is, where a unit may stand, and how one step moves. Later records replaced the machinery around those foundations: routes come from a geometric solver that always answers, crowds settle at contact around the ordered spot instead of taking assigned ring places, and collision follows the adopted game rules. This record keeps the foundation rules that still govern and names the retired early mechanisms so they are not re-argued as live options.

## Decision

**Ground and blocking**

- Terrain never blocks passage. Grass, dirt and forest floor are ground; the obstacle is the entity standing on the tile. A tree — a resource node carrying hit points — blocks its tile until spent and no longer worked, then the tile frees and dirt remains walkable. Bushes, mines and piles are not general blockers.
- Placement and routing are two questions with two predicates. A town-centre site or a seeded body may stand only on grass or dirt; a route may cross any walkable surface, forest floor included, because what blocks the route is the thing standing on the ground.

**Approach and standing points**

- A building's place is its footprint ground, not its anchor tile: deposit and work accept standing on or beside the footprint, with one tile of slack. A carrier's exclusion tile is the walkable yard beside the footprint, while the walk itself aims at the wall point.
- When a site turns solid, own and allied units standing on its ground are stepped aside before the ground closes; a farm is exempt because it is a floor and traps nobody. An enemy is never told to leave.
- An order to one spot orders every man to that spot. Bodies settle at contact around it — the younger arrival re-plans around, the older continues — and an order whose goal is held is kept and retried, never rewritten to an assigned ring place.
- A walk ends at the centre of its destination square. The square's corner stays the placement anchor, a separate function with its own job. Centred goals are moves, attack-moves, patrols, work stands and plain-ground rallies; a garrison rally, a rally onto a resource, and a spawn are not centred.
- Every walk click is accepted. The one plan made at order time answers the nearest reachable standing point to the click, ties broken in stable coordinate order, and the order's goal becomes that point — so no later re-plan, stall check or repath ever aims at a spot nobody can occupy. Gather, build and attack orders keep their refusals.

**Step and route shape**

- A step moves along the segment in integers: rounded components, never past the point, at least one raw unit on any axis that has a gap, and nothing at all on a zero step. Landing exactly on the point keeps position-equals-waypoint as the spend test, and a diagonal walk is no faster than a straight one.
- Routes bend where the ground does, at the body's own clearance: the body shrinks to a point, every obstruction box grows by the mover's radius with each box grown exactly once, and the geometry is exact integer arithmetic — no sampled segments and no floats. Touching a grown face is clear to the solver, and a route never straightens through a body the search planned around. The planner always answers — reached, or closest beside a walled-in goal — never a silence a caller could mistake for arrival.

**Search exactness**

- Step costs are the game's table, not a content pack's opinion: the cardinal, diagonal and estimate values are held beside the router and pinned by the conformance set, and route cost is not a gate anywhere. The straight-to-diagonal ratio belongs to the grid; dead cost knobs are deleted, not wired.
- No budget may truncate a search into sometimes-not-existing. A faster implementation must return the same routes, proven by identical checksums, and the solver carries no expansion counter to tune.

**Collision intent**

- Two units never pass through each other, and a crossing is deterministic and testable. Friends are solid with no alliance test in the collision path; a met body is answered by pause or by re-planning round it, never by pushing; the no-overlap test grows the tested box by its margin, tests, and resets, while terrain tiles are point-tested and never grown.

## Evidence

- **Owner rulings:** a tree blocks until cut and fully harvested, then dirt remains walkable (2026-10-31); grass and dirt passable, wood impassable as a *surface* for placement while the route rule is unchanged (2026-11-06); clicking into the middle of a forest must be allowed, walking round to the nearest legal standing point (2026-11-06); two units never pass through each other, with the mechanism then adopted from the original game (2026-11-02/03); crowds jam — every man to the ordered spot (2026-11-19).
- **Adjacent source:** the conference deck's shrink-to-point, grow-every-obstruction model agrees with the planning shape used here; motivational only, never a gate.
- **Measured at adoption:** with clearance removed, a route passed one raw unit from a wall corner; correcting the step to true segment length retimed the shipped scenario (380 s to 390 s) because diagonal walks had been inflated by root-two; an early bounded solver answered a base-sized window in tens of microseconds and declined rather than guessing outside its fence; flat search arrays took corner-to-corner search from 50.5 µs to 8.9 µs with identical route checksums and an unchanged acceptance hash — the win priced at match scale, not quoted as a scenario speed-up.
- **In-tree witnesses, read 2026-12-16:** terrain and placement predicates in `crates/data/src/map.rs:28-32,79-81`; tile centre at `crates/sim/src/lib.rs:1994-2000`; the segment step at `crates/sim/src/lib.rs:792-831`; the one-plan walk goal at `crates/sim/src/lib.rs:2473-2484`; footprint touch and approach at `crates/sim/src/lib.rs:5085-5127`; eviction at `crates/sim/src/world/sites.rs:280-308`; every man to the ordered spot at `crates/sim/src/world/sites.rs:732-737`; the router and its deliberately absent tile search at `crates/sim/src/ground.rs:10-14,325-354`; the always-answering solver at `crates/sim/src/geometry.rs:489-608`.
- **Crosscheck corrections at this sign-off:** four early mechanisms were found already superseded or absent in live code — assigned ring places, the early solver's bounds-and-fallback shape, flat-array tile search, and a hostile-pair step bound (search clean across the sim crate). The Decision above states the live end-state for each; the retirements are listed in Consequences. No code change is owed for any of them.

## Consequences

- **Retired, recorded here so they stay retired:** assigned ring places for a crowd (bodies now settle at contact around the ordered spot); tile-only passage decided without the body (grown boxes govern passage now); the two-attempt ground re-plan cap and its failed-search counter (withdrawn when the original was read — it counts nothing, and the removal re-priced the tick in the adoption work); the hostile-pair step bound (absent from the tree; the live answers are pause, re-plan and settle-at-contact); flat-array tile search and the early solver bounds (the tile search is deliberately absent and the solver always answers reached-or-closest, with the cost table kept only as the game's pinned numbers).
- **Process lesson kept:** continuous steering failed when only the step changed — aim, arrival and collision must change together, each with its own test. Geometry and step changes move acceptance hashes and are measured interleaved against the previous commit.
- **Cost discipline:** a tick cost that is not a function of the entity count is treated as a defect and hunted with the re-plan counter and the per-tick time split, not accepted as scale.
- **House sightings:** five hypotheses were refuted at adoption with tests and no production change; the sightings resolved as depth-drawn art over a footprint edge. One real residue stands deliberately: a walker interrupted by a building stops at its snapped standing point, which is the every-click rule's consequence, kept on purpose.

## Sign-off checklist

- [x] Owner verdict (sign / amend / rework): signed 2026-12-16 on the owner's written instruction to write and sign.
- [x] Crosscheck against live code before signing (2026-12-16): the four corrections in Evidence were found and folded in; Adoption-era guard tests were not re-verified by their original names (the suites were reorganized since), the covering behaviour suites stand.
- [x] No implementation slice: docs-only sign-off under the loop's docs-only exclusion — no behaviour change, no probe owed.
- [x] `MANIFEST.md`: seventeen alias rows to this record, the pending range narrowed accordingly.
- [x] On sign: seventeen bank rows deleted under the delete-on-signoff rule, their seventeen `decision-areas.toml` entries removed with them; `make decision-index`; live files regenerated clean.
- [x] Review note `docs/reviews/2026-12-16-0033-signoff.md` with `## Performance` and `## Stability`; commit by name; push.
- [x] Amendment 2026-12-21: ordered-spot terminology (owner instruction), no meaning change; review note `docs/reviews/2026-12-21-0033-spot-terminology.md`.
