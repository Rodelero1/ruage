# Other OSS pathfinding for U32 — 2026-12-02

**Answer:** No new OSS project attests the DE addresses. The only primary source that directly describes DE behavior is Raymi Klingers' Meeting C++ 2025 talk/slides (Forgotten Empires dev): short-range = shrink-to-point + expand AABB obstructions, convex-hull walk, cardinal-ray escape, one search-area expansion then closest-point fallback, fixed-point rewrite. Everything else below is a *design analog* (useful for porting hypotheses and tests), not evidence for `0x141077870` / `0x141059760` / `0x141078690`.

## 1. DE reverse-engineering notes (primary, non-code)

- **Klingers, "25+ Years of Pathfinding Problems with C++", Meeting C++ 2025** — slides at `meetingcpp.com/mcpp/slides/2025/25+Years+of+Pathfinding+Problems442903.pdf`, talk video `youtube.com/watch?v=lEBQveBCtKY`.
  - Short-range algorithm: (1) find AABB obstructions in area between A and B; (2) shrink A to point, expand obstructions (Minkowski margin); (3) convex hulls via gift-wrapping; (4) if not in same hull as goal, shoot cardinal rays to escape (4a: hit obstruction → sideways; 4b: hit hull → traverse); (5) at every vertex shoot ray at goal; (6) repeat; (7) brute-force smooth. Search-area escape: hulls escaping search area → expand once, else closest-point path; surrounded → expand once. Cap: up to 64 iterations / unique vertices.
  - Precision history: float `orient2d`-style sign flips → clip-through; x87 extended precision lost with SIMD/64-bit; fix = fixed-point using only `> < == + -` ops; self-verifying fuzz suite of 100+ cases.
  - Covers gap 3 (obstacle representation = expanded AABBs/circles, search-area bound + single expansion + closest-point fallback). Constrains gap 1: the epilogue at `0x141077870` is most plausibly closest-point/candidate selection after the ray/hull walk, not A* open-list handling — but the slides name **no functions or addresses**, so they cannot close U32 alone.
  - License: conference talk/slides — facts citable, do not copy slides verbatim.
- **RedRocket "Reversing Age of Empires 2: DE" (`redrocket.club/posts/age_of_empires/`, 2021)** — RTTI-based `AVTRIBE_Command` handler + move-unit sender (`+0xE2CAE0` as of June 2021), 8-param fastcall. Covers command dispatch, **nothing** on PathingSystem. Citable as negative evidence.
- **RE//verse 2026 talk announcement (Carl Svensson, Binary Ninja automation for DE decryption)** — tooling only; no pathing writeup found. No coverage.

## 2. AoE-likes with real pathfinding code

### 0 A.D. (Wildfire Games) — best structural analog, GPL-2.0-or-later
- `source/simulation2/components/CCmpPathfinder.cpp` — header states GPL v2-or-later. `UpdateGrid` / `TerrainUpdateHelper` / `ExpandImpassableCells` (clearance expansion via square max-dx-dy filter), `ComputePathAsync` (long) + `ComputeShortPathAsync` (short, with `clearance`, `range`, `avoidMovingUnits`, `group`), `CheckLineMovement`, `CheckBuildingPlacement` via `SimRasterize::RasterizeRectWithClearance`.
- `source/simulation2/helpers/LongPathfinder.h` — `ComputePath(hierPath, x0, z0, origGoal, passClass, path)`: tile-based JPS; doc comment "waypoints correspond to the centers of horizontally/vertically adjacent tiles". `Reload`/`Update` on grid change; `ComputePath` overload with `excludedRegions`.
- `source/simulation2/helpers/HierarchicalPathfinder.cpp` — `CHUNK_SIZE = 96` navcells; per-chunk flood-fill `InitRegions`; `MakeGoalReachable` (unreachable goal → nearest reachable point goal; non-point goal → reachable navcell nearest start); `FindNearestPassableNavcell`; `IsGoalReachable`; `GetConnectivityGrid`. This is the closest OSS instance of **post-search candidate handling** (nearest-reachable fallback) — pattern analog for the `0x141077870` epilogue, **not** dataflow evidence for it.
- `source/simulation2/helpers/VertexPathfinder.h` — `struct Vertex/Edge/Square/EdgeAA`; `ComputeShortPath(request, obstructions)` with clearance so a unit "will be able to follow the path with no collisions", restricted to a box of radius `range`. Direct analog for the **tile-search vs steering split** (tile JPS ignores units; vertex search is precise and avoids them — cf. `ICmpPathfinder.h` "long tile-based … ignores units, short vertex-based … avoids other units") and for **search-area bounds**.
- Passability = per-navcell bitmask (`NavcellData`, `IS_PASSABLE(grid,i,j,passClass)`, `pass_class_t` masks, `pathfinder.xml` + `pathfinder.rng`) with per-class clearance and slope/depth/shore tests — analog for bitmask-ignore *concept*, and rasterized static obstructions (`CCmpObstructionManager::Rasterize`) — but a different engine's classes, attests nothing at DE addresses.
- Covers: long-vs-short split, hierarchical reachability + goal fallback, clearance/rasterized obstructions, bitmask passability. Does NOT cover: DE epilogue dataflow, MapAnalysis walk entry, DE frontier structs. Facts citable; code is GPL — do not copy into the port, reimplement from behavior.

### OpenRA — hierarchical heuristic + reachability domains, GPL-3.0
- `OpenRA.Mods.Common/Pathfinder/HierarchicalPathFinder.cs` — `GridSize = 10`; abstract graph of per-grid connected regions; `abstractDomains` (equal domain ⇒ path exists ignoring blocking actors); `FindPath` overloads incl. unreachable-source handling via adjacent cells; `PathExists`; `BlockedByActor.None` vs `BlockedByActor.Immovable` subset (`ActorIsBlocking`/`ActorCellIsBlocking`, kept in sync with `Locomotor` rules).
- `OpenRA.Mods.Common/Pathfinder/PathSearch.cs` — A* with `DefaultCostEstimator` (diagonal/octile heuristic), `heuristicWeightPercentage`, `BlockedByActor` checks, `CellInfoLayerPool`.
- Covers: hierarchical heuristic guiding local search (same idea class as DE mip-mapped long path), reachability-without-search, immovable-actor subset. Does NOT cover: DE bitmask ignores, DE frontier structs, epilogue dataflow. Per-locomotor terrain costs, not DE tiles. Citable; GPL-3.0, do not copy.

### SpringRTS / Recoil — quadtree + movetype-parameterized costs, GPL-2.0
- `rts/Sim/Path/QTPFS/PathManager.h` (header: "GPL v2 or later") — quad-tree node layers per path type, `PathCache`, shared/partial-shared paths, damage-map update tracking (`MapChangeTrack`, `DAMAGE_MAP_BLOCK_SIZE = 16`); modrules `pfHcostMult`, `qtMaxNodesSearched`, `pfRawMoveSpeedThreshold`.
- Legacy HAPFS (HA*) + `MoveDefHandler`/`MoveMath`: footprint (`xsize/zsize`), `maxSlope`, depth, `speedModMults`, `avoidMobilesOnPath`, `allowDirectionalPathing`.
- Covers: coarse/fine resolution tradeoffs, movetype-parameterized costs, async/repath behavior. Does NOT cover: DE convex-hull short path, bitmask ignores, any DE address. Citable; GPL-2.0, do not copy.

### Stratagus/Wargus (Warcraft-II engine) — small-code A* with unit-cost split, GPL-2.0
- `src/pathfinder/astar.cpp` — `AStarFindPath` (Manhattan `AStarCosts` ×8 greedy factor), `CostMoveTo` (tile `MovementMask`; moving units crossable at `AStarMovingUnitCrossingCost = 5`; fixed/enemy units blocked or costly; fog `AStarUnknownTerrainCost`), `AStarMarkGoal` with min/max-range circular goal visitor, `AStarSavePath` direction trace-back, `AStarMaxSearchIterations`, configurable via `AStar("fixed-unit-cost", …, "moving-unit-cost", …)` in `war1gus/stargus` `stratagus.lua`.
- `src/include/pathfinder.h` — result codes `PF_FAILED/UNREACHABLE/REACHED/WAIT/MOVE`; `PathFinderInput` (unit, goal, size, min/max range); `TerrainTraversal` flood-fill helper.
- Covers: tile+object cost separation, range-goal/adjacent-goal handling (nearest analog at small scale to candidate handling), iteration-bounded search. Does NOT cover: hierarchy, convex hulls, bitmask ignores, DE addresses. 1999-clone lineage — treat as pattern only. Citable; GPL-2.0, do not copy.

### FreeAoE (sandsmark/freeaoe) — no pathfinding to cite, GPL-3.0
- `src/` listing (`src/mechanics/`: `UnitManager.cpp`, `Map.cpp`, `Unit.cpp`, …) contains **no pathfinder module**; `README.md` TODO lists "Performance (especially the path finding)" and "Map analysis stuff" as unfinished. Genie-data-compatible, not DE-derived. Covers nothing for U32. Citable only as a negative result. GPL-3.0.

### MicroRTS — textbook A* only, GPL-3.0 (deprecated)
- `src/ai/abstraction/pathfinding/AStarPathFinding.java` — 4-directional Manhattan A* with static buffers, `findPathToPositionInRange` (range-goal). Covers the trivial range-goal concept only; proves nothing about DE. Citable; GPL-3.0, do not copy.

### guinzoo/rts-path-finding — rough+precise two-phase, license unverified
- `README.md`: phase 1 rough (A*/JPS/JPS+ on grid, obstacles ignored), phase 2 precise "wall tracing" in continuous space; borders must be unwalkable. Wall-tracing rhymes with DE cardinal-ray escape but is Dota-2-inspired hobby code with no DE link. Covers nothing attestable. Check `LICENSE` before any reuse; cite facts only.

## 3. RTS literature (directly applicable sub-problems only)

- **Botea, Müller & Schaeffer 2004, "Near-Optimal Hierarchical Path-Finding" (HPA*)** — clusters + border entrances + intra/inter abstract edges with cached crossing costs; ~10× faster than optimized A* at ≤1% suboptimal; notes small-path overhead and dynamic-update cost. Directly applicable to gap 3 (long-path design/test oracle: hierarchy trades optimality for speed; short paths may bypass hierarchy). Theory only — attests no DE address. Citable paper.
- **Silver 2005, "Cooperative Pathfinding" (CA*/HCA*/WHCA*, AIIDE)** — space-time reservation table (hash on x,y,t), wait moves, windowed replanning; industry baseline comparison vs Local-Repair A*. Applicable only if U32's moving-unit handling turns out to be reservation-like; DE short path per Klingers is geometric (hulls/rays), so cite as the rejected alternative / test contrast, not as DE behavior.
- **Steering vs tile-search split / touch-inclusive collision** — no paper needed: the citable OSS instances are 0 A.D.'s long-vs-short split (`ICmpPathfinder.h`: tile JPS vs vertex search) and clearance-based expansion (0 A.D. `ExpandImpassableCells`, `VertexPathfinder` clearance param; Stratagus unit-footprint `CostMoveTo`). These model the *concept*; DE's touch semantics must come from the binary/fuzz tests, not from these.

## Bottom line

| Project | Covers (for U32) | Gap left | License |
|---|---|---|---|
| Klingers Meeting C++ 2025 talk/slides | Short-path obstacle model (expanded AABBs), ray/hull algorithm, 1× expand + closest-point, fixed-point | No addresses/functions; cannot close U32 alone | Talk — cite facts, don't copy |
| 0 A.D. | Long/short split, hierarchical reachability + nearest-goal fallback, clearance + rasterized obstructions, bitmask passability | Not DE dataflow/structs | GPL-2.0-or-later — reimplement, don't copy |
| OpenRA | Hierarchical heuristic, reachability domains, unreachable-source handling, immovable subset | Not DE ignores/frontier/epilogue | GPL-3.0 — don't copy |
| Spring/Recoil | Quadtree layers, movetype costs, repath/async behavior | Not DE short path or addresses | GPL-2.0 — don't copy |
| Stratagus | Tile A* + moving/fixed unit costs, range goals, result codes | No hierarchy/hulls/ignores; 1999-clone | GPL-2.0 — don't copy |
| FreeAoE | Nothing (no pathfinder; TODO only) | All three gaps | GPL-3.0 |
| MicroRTS | Textbook A* + range goal only | All three gaps | GPL-3.0 |
| guinzoo/rts-path-finding | Rough+precise two-phase idea | No DE link | Unverified — check first |
| RedRocket post / RE//verse talk | Command dispatch / tooling | PathingSystem untouched | Blog posts — cite only |
| HPA* paper / Silver 2005 | Long-path oracle / reservation contrast | Theory, no DE attestation | Papers — cite |

**Skepticism note:** none of the above names `0x141077870`, `0x141059760`, or `0x141078690`, and none models DE-style bitmask ignores. The port's DE-specific facts must still come from the binary + Klingers-constrained fuzz tests; use OSS only for design vocabulary and negative-test patterns.
