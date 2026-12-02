# Task 3: the refinement crossing is pinned outside bodies — no port, the tier is gone

*2026-11-30. DE-pathfinding slice 3 of 7. Test-only: the brief's Steps 3–4
assume a live `Levels::refine` to port. It does not exist in this tree, so the
slice lands the regression test and the address citation, not a port — same
shape as Task 2. `make ai-review` was attempted and produced nothing to fold:
the run failed with no LLM configured on this box (0 files reviewed, 0
comments, "check your LLM configuration and API key").*

## What was done

- Verified, not assumed, that the tier-refinement engine is gone. `grep`
  over `crates/` for `refine|chain_leg|levels|tier|first.?passable` finds no
  refinement code: the hits are minimap "crossing lines", camera "zoom
  levels", and `ground.rs`' own header declaring the absence
  (`crates/sim/src/ground.rs:10-13` — levels, refinement D296-D302/D322,
  tier arm D301/D338/D344-D347, all deleted). There is no `levels.rs`, no
  `Levels::refine`, no `chain_leg`. The New Way slice (`aafb740`, "route all
  movers through the geometric solver, delete the tile system") removed the
  whole stage the brief's Step 3 would have edited.
- New test `crossing_outside_bodies`
  (`crates/sim/tests/geometry_walkability.rs`, new file per the brief): open
  16x16 ground, corridor (4,5)->(12,5), friend seated at (8,5) as a grown box
  (half 4,000 + reach 4,000). The straight leg's midpoint is the body's own
  centre `(170000, 110000)` — the test asserts it sits strictly inside the
  grown box, so the fixture provably exercises D350's defect geometry (the
  deleted `Levels::refine` put its geometric interpolation exactly there).
  It then asserts the solver's answer: reaches the exact goal, no waypoint
  stands inside the grown box, and the *walked* polyline (`from` prepended,
  mirroring `ground.rs:469-471`, since `route_with` strips the standing
  point) certifies clean via `verify_path`.
- No production change. The crossing already consults bodies by construction:
  `solve` grows terrain *and* bodies into one set (`geometry.rs:541-549`),
  rejects inside-box and shared-corner vertices in the greedy pick
  (`geometry.rs:697-701`) and the foray pick (`geometry.rs:825-829`), and
  smooths only over `ray_hit`-clean legs (`geometry.rs:871-882`). A
  passability-consulting crossing helper would change behavior to no effect.
- Watched red→green: the first version asserted the naive interpolated
  crossing stands outside the box and failed with `interpolated crossing
  (170000, 110000) must stand outside the grown body box`; the committed
  version keeps that geometry as the fixture guard (assert-inside) and pins
  the solver's waypoints outside. PASS on the committed form.
- Address table cited, both recorded per the brief. HD `FUN_007eeda0` (cell
  expanded to tile span `x << level..((x+1) << level) - 1`, scanned tile by
  tile along the direction bit, first passable tile wins, crossing
  interpolated) from
  `docs/archive/research/pathfinding-levels-evidence.md` §`FUN_007eeda0`;
  HD `FUN_00801a20` (tile free iff every body on it is in the ignore list)
  from `docs/archive/research/movement-in-the-binary.md`. DE: no
  refinement/tier pass was isolated in
  `docs/archive/research/de-pathfinding-read-2026-11-30.md` (bounded
  absence — the read maps the walk entry `0x141059760`, the blocked test
  `0x14111d0c0`, the segment test `0x14111d8e0` among 13 sites including the
  walk `0x141059990` and ActionGather `0x140b9374c` in §4, but no coarse
  chain or refinement); the DE body-aware crossing check is that segment
  test. Binary paths normalized to `/app/ruage/AoE2DE/` and
  `/app/ruage/Age2HD/`.

## Performance

- Router-level A/B (scratch probe, deleted after the run): the old behavior
  (geometric interpolation) fails certification — midpoint `(170000,
  110000)` inside the grown box — while the solver answers 3 waypoints,
  FNV `6de27979190eb01d`, byte-stable across reruns and identical to Task
  2's corridor-single hash, i.e. the crossing pin costs nothing over the
  segment pin: one `route_avoiding` over 1 grown box, sub-millisecond.
- Full workspace suite: 929 passed / 19 failed / 23 ignored, against HEAD
  (`4ee4077`) 928 / 19 / 23 — the delta is exactly the new test. All 19
  failures panic on the absent generated pack (`config/gamedata/units.toml`
  / `effects.toml`, D8; the 4 sim-side ones at `tests/common/mod.rs:224`),
  none route-related, none touched by a test-only addition to an
  otherwise byte-identical tracked tree.
- `cargo clippy --offline --all-targets -- -D warnings` clean (exit 0; the
  two manifest `[lints]` warnings in `crates/harness`/`crates/script`
  pre-exist), `cargo fmt --check` clean.

## Stability

- Attacked the never-inside-a-body gate at both levels the defect had: the
  waypoint test (`verify_path` over the route points alone — a leg-only
  check would miss a vertex standing inside a box whose legs merely touch
  faces) and the walked-polyline test (entry leg included — a bare route
  has no entry leg to certify, the same vacuity Task 2's fix round caught).
- Determinism: identical FNV hash across reruns; vertex order is coordinate
  order, rect order slice order, so the crossing is stable run to run.
- Named limits: the World-level A/B (crowd seating overlap over ticks) is
  impossible on this box — no `config/gamedata/units.toml`, every World
  fixture skips or panics at `common/mod.rs:224` — so overlap stays N/A and
  the probe above is router-level only. World behavior is unchanged anyway:
  no production code moved.
