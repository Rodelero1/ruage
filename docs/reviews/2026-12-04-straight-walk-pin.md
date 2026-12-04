# Review — straight-walk pin at `route_avoiding` (U32 geometry)

## What changed
- Test-only pin + compact. No production code changed (`git diff --stat`: `crates/sim/tests/ground.rs` +26, `docs/next-step.md` +6).
- New test `u32_straight_walk_at_production_seam_is_one_waypoint` (`crates/sim/tests/ground.rs:178`): 120×120 all-grass, towers at (67,40)/(71,44)/(75,48)/(79,52), walk centre(63,40)→exact (80.625,56.917) via `route_avoiding(SCALE, from, to, 0, &[], true)` — the production seam (`lib.rs:2118` via `plan_path_with`, reach 0 with no pack, empty avoid, foray_near true). Asserts 1 waypoint ending on the goal. Expected value from the save (`docs/reviews/2026-12-02-u32-archer-walk.md`), not the code; follow-DE ruling `bbca9ba`.
- Compact prepended to `docs/next-step.md` before touching code.

## RED → GREEN (mutation-watched, named)
- GREEN on true code first run: `u32_straight_walk` ok.
- RED watched by temporarily blocking lane tile (72,48): `assertion left == right failed ... left: 2 right: 1` with route `[(1440000,980000),(1612500,1138340)]` at `ground.rs:194` — the lane-block forces a corner, as DE must. Restored to GREEN. No honestly-written assertion fails on the true lane (behavior already correct), so the mutation RED is the watched-fail, stated here per the no-silent-slips rule.

## Performance
- Measured: `cargo test -p ruage-sim --test ground` → 7/7 passed in 0.01s (10ms); pin alone in 0.00s.
- Measured: `cargo clippy --offline --all-targets -- -D warnings` clean in 45.55s; `cargo fmt --check` clean.
- Measured: full `cargo test --offline --no-fail-fast` → 7 target failures, all in other test binaries (click_on_a_building, click_spot, contact_needs_one_collision, group_move, modifiers, replan, right_of_way). Test-only diff cannot regress them (each binary links unchanged production code); `replan` re-ran on the stashed clean tree and fails identically (1.68s clean vs 1.72s with slice — noise, 0% real delta by construction since no production lines changed).
- Correction: earlier in the slice I said "6 tests" for the ground file; it is 7 with the new pin (6 before + 1). Count misreported once, fixed here.

## Stability
- Attacked: lane-block mutation (above) goes RED as required; off-lane towers stay out of the answer (pin would catch a neighbourhood-collection regression in `solid_rects`); walled-in goal and off-map `None` stay covered by the existing `a_walled_in_goal_ends_beside_the_goal` / `tile_of` tests, not re-pinned here.
- What else stands where the change stands: `solid_rects` margin (9 tiles), reach stamping, `foray_near` flag — all exercised through the pinned seam, so a regression in any of them breaks this pin. Bare `route` (no production caller) deliberately not pinned.
- No new failure modes: no production lines, no new deps, no pack reads. Foreign/untracked files (`.ssh/`, `AoE2DE/`, `w1*.aoe2scenario`, pngs) untouched and unstaged.
