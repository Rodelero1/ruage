# Crosscheck 2026-11-30: the plan's body test (register row 1) — HD, DE, tree

Owner order 2026-11-30: mitigate differences, HD+DE crosscheck first, owner decides. Evidence order per AGENTS.md: HD binary first, DE port second, tree last.

Register claim (`docs/divergence-register.md:27`): the game stamps a stander as blocking EVERY tile its grown box touches (rect clamped to tile indices, stamped) via `FUN_007f9d80 -> FUN_007f9b70 -> FUN_007f6ff0`; ours blocks a tile only when its CENTRE is inside the box, so an off-centre body blocks less and a corner body blocks nothing.

## 1. HD (rung 0)

- **Filter clause — CONFIRMED, quoted.** `docs/live/pathfinding-movement.md:2887-2893` (D341) quotes the decompilation verbatim:
  `if (((local_10 <= iVar4) && (iVar4 = (**(code **)(*piVar3 + 0x2a0))(), iVar4 == 0)) || iVar6 < param_6) { ... FUN_007f6ff0(&box, 1); }`
  with `[vtbl+0x2a0]` = the same `isMoving` `FUN_008a4360` logs. D349 (`decisions-2026-11-24.md:8146-8150`) re-reads the same expression as `(not on mover's own list) AND (not moving)`. Only callers `FUN_007f96b0`/`FUN_007fbab0`, never the levelled search (`conformance-sequence.md:64-68`).
- **Grown box — CONFIRMED, addressed.** `reviews/2026-11-28-0020-crosscheck.md:11`: grown box `@0x7f9e45–0x7f9e9c` in `FUN_007f9d80`; query box grown by `+0x268` both axes in `FUN_00840830`, four `ja` = collide on `<=`, owner `-2` sentinel.
- **Clamp rule (`FUN_007f9b70`) — CONFIRMED BY CITATION ONLY, no pseudocode quote in tree.** D350 (`decisions-2026-11-24.md:8176-8178`) states "grows the stander's box by the mover's radius, clamps it to tile indices (`FUN_007f9b70`) and calls `FUN_007f6ff0(rect, 1) — the *whole* rectangle is blocked", but no session ever pasted `FUN_007f9b70`'s body. The clamp direction (floor/ceil, edge-inclusive) is unread.
- **Stamp rule (`FUN_007f6ff0(rect, 1)`) — CONFIRMED AS WHOLE-RECTANGLE, mechanism citation only.** Same D350 sentence is the only source; `1` = blocked. No per-tile loop quote exists in the tree.
- **Off-centre / corner consequences — DERIVED HYPOTHESIS, measured on our engine, not a binary string.** D350 built the discriminator: a body on a lattice corner + diagonal walk, walker centre within **7,677 / 7,612 raw** of the stander against the **8,000** the pair needs (walk (10,10)->(20,20), `decisions-2026-11-24.md:8168-8172`). Both faithful sub-ports (rectangle; smoothing bodies) were reverted because the fixture still failed — the clip was in `refine`'s geometry crossing, polyline `(15.5,16) -> (16,16.5) -> (20.5,20.5)`. Fixture preserved OUTSIDE the tree at `/opt/data/cache/scratch/age2hd-pending-fixtures/body_blocks_its_tiles.rs`; verify it still exists before citing it as the witness.
- Related HD reads that constrain the port: four `<=` on grown boxes (`FUN_00840830`, register row 5, P3); past rule (`path+0x10` vs `lastMoveTime`, D320); pause `setPause(rand*1.25/32767+0.25)` 0.25–1.5 s, lower id wins (`movement-in-the-binary.md:155-197`).

## 2. DE — `librematch/genie` (AGPL-3.0, read only, sha `6eb73570` per `docs/prior-art.md:243`)

- **Port file + rule (`docs/prior-art.md:334-342`, 2026-11-16 section).** `pathing/mod.rs:343-360`: a standing object with an obstruction record keeps a rectangle in the obstruction mesh, **refreshed while it is not moving and removed the instant it moves** (`if moving == MoveState::Moving { ... mesh.remove(shape_id) }`). `movement/walk.rs:92`: on a hit the walker pauses the met unit (`pauses.push((id, hit_pause(...)))`, ally 0.1 s, anyone else 0.5 s) into `objects/release.rs:209-223` (`level.pause_time = pause`); otherwise the walker drops its walked level so the parent re-plans. Only field ever written into a met body is that pause timer. Only ordering-off-spot path is `move_aside`, and it fires for a **building foundation placed over a unit**, not villager convergence; `movement_tuning.pushed` (0.25) is an overlap threshold, not a push.
- **Verdict vs HD: SAME rule, DIFFERENT mechanism and DIFFERENT pause values.**
  - Agree: a stander is real plan geometry; a moving body is not in the plan at all; no pushing; hit answered by pause + re-plan.
  - Differ: HD inserts a **per-search tile rectangle** (`FUN_007f9d80` chain, flat search only); DE keeps a **persistent obstruction-mesh rectangle** refreshed while standing. HD pause is 0.25–1.5 s seeded, lower-id wins; DE pause is 0.1 s ally / 0.5 s anyone else. The 2026-11-28 DE leg (`reviews/2026-11-28-0020-crosscheck.md:17-22`) independently confirms the shape split: grown-box confirmed by citation (mover-side `0x14120ce47`, `0x14111c660`), no target-done / exact-waypoint log strings in DE, extras unverifiable none contradicted.
  - Sibling (not DE, for context): `Zaydme/openaok` `src/ecs/Navigation.cpp:230` skips self/target/`moving`/march members, survivors become boxes the A\* may not touch; `kKeepApart = 3/4` of radii sum is a step tolerance, never a displacement (`docs/prior-art.md:316-332`).

## 3. Tree (rung: what ours does TODAY)

- **The register prose is STALE (D282-era).** `inside_a_body` no longer exists in `crates/sim/src` (only a doc comment at `lib.rs:3280` references it). Since New Way Task 5 (commit `aafb740`, verified in `crosscheck-2026-11-30-0014-sources.md:11`), every route goes through the geometric solver — there is no tile-centre test anywhere on the plan path.
- **What the port must actually change:**
  - `crates/sim/src/geometry.rs:33-42` — `grown()` (`half + reach` per axis) and `point_inside()` (strict `<`; touching = clear, i.e. contact point).
  - `crates/sim/src/geometry.rs:80-109` — `segment_crosses()` (separating-axis; `sx1 <= min_x || sx0 >= max_x ...` = touching excluded).
  - `crates/sim/src/geometry.rs:523` — `pub fn solve()` (sole router); `geometry.rs:902` — `verify_path()` certifies points + legs against grown boxes.
  - `crates/sim/src/ground.rs:449` — `route_with()` feeds `solid_rects()` + caller's `avoid` into `solve`; `ground.rs:25-32` (`Clear` doc cites `FUN_007f9d80` growth).
  - `crates/sim/src/lib.rs:1964-2034` — `standing_bodies()` builds the `Clear` list (mover by id, D331 `lib.rs:1974-1977`); **the D349 third clause lives at `lib.rs:1998-2004`: `has_route && moved` skips the box**, with the comment stating it is deliberately conservative (dropping the route half made every crowd's own boxes unplannable — reverted in-session, three `NoPath` refusals, pile census bit-identical).
- **Pinning tests:** `crates/sim/tests/moving_bodies.rs:70` (`a_standing_body_with_a_route_is_planned_round` — 600 ticks, 0 inside, closest gap 30,018 raw); `crates/sim/tests/planning_round_bodies.rs:85` (`a_body_the_mover_overlaps_is_still_planned_round`); `crates/sim/tests/geometry_*.rs` (6 files); `contact_needs_one_collision` (D349 witness); pile census `collision_probe` + `pile_probe` (mate 0 / past 500 / neither 164).
- **D349 context the port must not re-break:** spent-route re-plan aims at route end or task `to` (`replan_goal`, `lib.rs` motion); `Task::Move` with empty route walks the task direction; dropping `has_route` replans every crowd (measured, reverted); past chain needs the fresh `created` stamp (D320).

## Priced port sketch (test-first, after owner rules)

1. **Failing test first:** re-materialise `body_blocks_its_tiles.rs` from `/opt/data/cache/scratch/` into `crates/sim/tests/` (corner stander + diagonal walk; assert walker never enters grown box AND still arrives). Watch it fail against `solve`/`verify_path`. Cost: S (test only).
2. **Function change:** extend `Clear` planning input so a stander's grown box forbids the tiles it touches the way `FUN_007f6ff0(rect,1)` does — i.e. the solver's `avoid` rects (already grown boxes) become the stamp, and any tile-based fallback (`Closest` settle onto tile centre, `ground.rs:456-550`) must refuse centres inside a grown box. Touch rule stays excluded (`<=` is the game's contact; P3's `<`-vs-`<=` stays its own row). Keep `has_route && moved` untouched. Cost: M (one function + settle rule, geometry-only).
3. **Pin:** `moving_bodies`, `planning_round_bodies`, `geometry_*`, `contact_needs_one_collision` green; pile census (`collision_probe` 36k ticks) moves or is reported unchanged; acceptance 48k ticks A/B (re-paths, wall time, hash) — D357 showed arrival separation multiplies re-paths ×8, so measure before claiming.
4. **Regression risks:** crowds unplannable again (D349's three `NoPath`s); `Closest` settle landing inside a box it just forbade (infinite re-plan); smoothing (`solve`'s two-index pass) deleting the waypoint that bent round the box — D350 proved rect-only is a half-fix, so the slice must certify legs AND points together (`verify_path`), or park as D350 did.

## Verdicts

| Register sub-claim | Verdict |
|---|---|
| Filter = not-ignored AND not-moving (`FUN_007f9d80:45`) | **Confirmed** (quoted expression, D341/D349) |
| Growth by mover radius | **Confirmed** (HD `@0x7f9e45–0x7f9e9c`; DE mesh rect agrees in shape) |
| Clamp to tile indices (`FUN_007f9b70`) | **Confirmed by citation, body unread** — no pseudocode quote; edge rule unknown |
| Whole-rectangle stamp (`FUN_007f6ff0(rect,1)`) | **Confirmed as rule, mechanism citation only** |
| Ours = centre-inside-box | **DRIFTED** — true of the D282 tile era, false of today's geometric solver (strict-inside + touching-clear) |
| DE agrees | **HD≠DE on mechanism + pause values, agrees on stander-blocks rule** — owner picks which to copy |
| D349 third clause must stay | **Confirmed** (`lib.rs:1998-2004`, measured revert) |
