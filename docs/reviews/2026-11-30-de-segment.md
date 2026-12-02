# Task 2: the segment test sees bodies — pinned, no production change

*2026-11-30. DE-pathfinding slice 2 of 7. Test-only: the brief's Step 3
(`route_with` bodies-in-segment) is already the tree's shape, so the slice
lands the regression test and the address citation, not a port.*

## What was done

- New test `segment_blocked_by_body_reroutes`
  (`crates/sim/tests/geometry_movers.rs`): straight corridor (4,5)->(12,5) on
  open ground, friend seated mid-segment at (8,5) as a grown box (half 4,000 +
  reach 4,000). Asserts the route bends (exactly 3 waypoints, not the straight
  leg), still reaches the exact goal, and certifies the *walked* polyline —
  `from` prepended before `verify_path`, mirroring `ground.rs:469-471`,
  since `route_with` strips the standing point (`ground.rs:552-554`) and a
  bare route has no entry leg to certify. Fix round 1 hardened both: the
  committed test first certified the bare route (entry leg uncertified) and
  asserted only `> 1`; both corrected, `== 3` stable across reruns.
- No production change. The brief assumed the old tree's body-blind
  `chain_leg` (`docs/divergence-register.md` §1, D350); the New Way slice
  (`aafb740`) deleted the tier with it. The geometric solver's segment test
  (`ray_hit` over the grown boxes, `crates/sim/src/geometry.rs`) already
  certifies against terrain *and* bodies in all three places that matter: the
  greedy re-ray, the foray corner pick, and the brute-force smooth. A port here
  would change behavior to no effect.
- Address table cited, both recorded per the brief: HD `FUN_008acf20`
  (two-index smoothing pass) -> `FUN_00840c60` (radius-grown segment test) ->
  `FUN_00841020`/`FUN_00841220` (per-object test, units in it) from the
  register and D350; DE segment test `0x14111d8e0` with its 13 call sites
  including the walk (`0x141059990`) and ActionGather (`0x140b9374c`) from
  `docs/archive/research/de-pathfinding-read-2026-11-30.md` §4. No separate DE
  smoothing pass was isolated in that read (§6 absence sweep), so the game
  pass shape is recorded, smooth nothing. Binary paths normalized to
  `/app/ruage/AoE2DE/` and `/app/ruage/Age2HD/`.

## Performance

- Router-level A/B probe (scratch, deleted after the run): two-wave 11-body
  crowd (rows 6 and 9, x 2..=12) plus corridor-single plus diagonal, 4
  scenarios, FNV hash over raw route points. Worktree vs BASE (`8904765`)
  byte-identical: through-waves 1 pt `3a34d813c5ddc08d` (near and replan),
  corridor-single 3 pts `6de27979190eb01d`, diagonal 5 pts `c173f348d1f4864d`,
  total 10 waypoints both sides, 4/4 scenarios `verify_path` clean in 0.01 s.
- Full workspace suite: 928 passed / 19 failed / 23 ignored, against BASE
  927 / 19 / 23 — the delta is exactly the new test (+1). All 19 failures
  pre-exist at BASE and panic on the absent generated pack
  (`config/gamedata/units.toml`, D8), none route-related.
- `cargo clippy --offline --all-targets -- -D warnings` clean,
  `cargo fmt --check` clean.

## Stability

- Attacked the never-through-blocked gate, not the waypoint count: the test
  certifies the *walked* polyline (from-leg prepended — a bare `[goal]` route
  has no legs and certifies vacuous, which the first scratch probe proved by
  missing the crossing), and the body-blind control leg
  `(90000,110000)->(250000,110000)` fails `verify_path` with
  `segment 0 ... crosses box at (170000,110000)` — the exact failure the old
  smoothing certified.
- Determinism: identical FNV hashes across the two commits; vertex order is
  coordinate order, rect order slice order, so the bend is stable run to run.
- Named limits: the World-level A/B (two-wave 11-man crowd, 800 ticks, seed 7)
  is impossible on this box — no `config/gamedata/units.toml`, every World
  fixture skips or panics at `common/mod.rs:224` — so repaths stay N/A and the
  probe above is router-level only. World behavior is unchanged anyway: no
  production code moved.
