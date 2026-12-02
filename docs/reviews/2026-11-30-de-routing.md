# Task 5: the long walk stays near the walk and answers Closest — solver kept, port filed as U32

*2026-11-30. DE-pathfinding slice 5 of 7. Test-plus-record, same shape as
Tasks 2–4: the brief asks for an owner pick between solver-kept and a
PathingSystem port, no pick is on record, and no port is derivable from the
Task 1 table — so the slice pins the keep-solver behavior with two watched
red→green tests, files the port question as U32, and changes no production
code. `make ai-review` was attempted and produced nothing to fold: the run
failed with no LLM configured on this box ("all 1 file review(s) failed —
check your LLM configuration and API key"), the same wall Tasks 2–4 hit.*

## What was done

- Verified, not assumed, that no PathingSystem port is derivable. The Task 1
  table (`docs/archive/research/de-pathfinding-read-2026-11-30.md`) locates
  the walk entry (`0x141059760`), the PathingSystem predicate (`0x1410791c6`,
  `*0x220` vs 0.0), the integer squared tile-delta frontier key, and the
  post-search candidate `0x141077870` — but parks `0x141077870` with its full
  arg/dataflow unread at all three epilogue call sites
  (`0x14107a06c/118/224`, §5 open item 9), isolates no entry/frontier
  structure, and records the HD parent path as refuted in DE (zero
  `AddFuture` strings in exe and dump, §6). A port written from this table
  would be HD idiom in DE clothing — declined per the controller ruling.
- Two new tests (`crates/sim/tests/geometry_movers.rs`), both 56-tile walks
  on the 64-wide map — past the old 16-tile tier gate — through the full
  engine every land mover uses (`ground.route_avoiding`: border strips in
  `solid_rects`, `solve`, Closest settle):
  - `long_walk_sealed_wall_stops_beside_it`: full-height tile wall at x = 30
    (tile-sized rects, grown by reach 4,000 into one sealed mass, border
    strips sealing both map edges). One standoff point on tile 29's centre
    `(590000, 110000)`, near side of the grown face, `verify_path` clean,
    every waypoint inside the solver's search-area bound (from/to box + one
    8-tile expansion, `geometry.rs:614`), `pyramid_builds() == 0`.
  - `long_walk_sealed_goal_stops_beside_it`: goal (60,5) sealed in a tile
    ring. Solver-level verdict pinned directly:
    `matches!(solve(...), WayRoute::Closest(_))`. One standoff point on tile
    57's centre, same near-side/bound/clean/pyramid pins.
- Watched red→green: both tests first asserted the wander shape (route
  reaches the goal) and failed — wall stopped at `(590000, 110000)`, ring at
  `(1150000, 110000)`, one waypoint each. The committed form pins those
  endpoints plus the near-side, bound, and clean properties. Stable across 3
  consecutive runs (exact-endpoint asserts held every run).
- Filed **U32** (`docs/mechanics/README.md`, `docs/decision-areas.toml` =
  "Pathfinding & movement"): keep-solver vs PathingSystem-port, with the
  evidence it needs (live attribution of `0x141077870`'s args + the
  entry/frontier structure, or an owner keep-solver ruling) and the
  no-structure-claims bar until then.
- No production change. `solve` + `route_with` already answer Closest beside
  sealed ground, bound the walk, and build no pyramid; an engine-shape edit
  would change behavior to no effect.

## Performance

- Router-level A/B (scratch probe, deleted after the run; FNV-1a over raw
  route points, worktree vs BASE `4d57369` via stash): open 56-tile walk 1
  waypoint `8a979dd9e94faf53` (~0.12 ms), sealed wall 1 waypoint
  `b515d615393adc42` (~80 ms — the foray burns its fuel before the stall),
  sealed pocket 1 waypoint `ab0fd84abdfa6bae` (~46 ms). All three hashes
  byte-identical worktree-vs-BASE: the slice costs nothing because it moves
  no production code.
- Full workspace suite (`CARGO_HOME=/tmp/home/.cargo cargo test --offline
  --no-fail-fast`): worktree **933 passed / 19 failed / 23 ignored** vs BASE
  **931 / 19 / 23** — delta exactly the two new tests. All 19 failures
  pre-exist at BASE and panic on the absent generated pack
  (`config/gamedata/units.toml`, D8), none route-related; structurally
  unattributable (test-only addition, tracked tree otherwise byte-identical).
- `cargo clippy --offline --all-targets -- -D warnings`: clean (exit 0;
  two manifest `[lints]` warnings pre-exist). `cargo fmt --check`: clean
  (after one `cargo fmt -p ruage-sim` pass over the new tests).
  `tools/conformance_audit.py`: pending 0, unchanged.
  `tools/test_decisions.py`: 68 tests, 1 failure — identical at BASE
  (pre-existing Areas wiring failure, untouched by this slice).

## Stability

- Attacked the two functional gates plus determinism. Never-through-blocked:
  the walked polyline (`from` prepended, mirroring `ground.rs:469-471`)
  certifies clean against the grown mass in both tests — a bare-route check
  would miss the entry leg, the vacuity Task 2's fix round caught. Never
  stuck: both tests `expect("the solver always answers")` on sealed ground.
  Determinism: byte-identical FNVs worktree-vs-BASE plus 3 consecutive green
  runs on the exact-endpoint asserts.
- Named limits, measured, not fixed in-slice (each is a follow-up, not a
  silent pass):
  - Bare `solve` (no ground layer) routes *around* a full-height wall
    off the map's south edge (`(596000,-4000) → (624000,-4000)`, y < 0 on a
    16-row map) and answers `Reached`: the map-edge seal lives in
    `solid_rects`' border strips, not in the solver, so callers that bypass
    the ground layer inherit no seal. Filed as a follow-up (ship-layer
    callers route water rects through bare `solve`).
  - At reach 0 with tile-spaced rects, adjacent grown boxes merely touch and
    the walk threads the shared-face seam straight through a full-height
    wall (`Reached`, `verify` clean — touching counts as outside by design,
    `shared_corner` deliberately admits face seams). Realistic reaches
    overlap the boxes and seal the wall (both committed tests run at reach
    4,000). Touching-semantics changes are a cross-cutting slice of their
    own (arrival/separation/contact all read touching as contact), not a
    drive-by in this one.
  - World-level A/B (crowd ticks, repaths, overlap) stays impossible on this
    box — no `units.toml`, every World fixture skips/panics — so the probe
    above is router-level only; recorded, not faked.
