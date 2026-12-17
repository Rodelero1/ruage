# OPEN — next ADR group after 0035: owner direction owed

**Where this stands:** ADR 0035 signed (`fcd6d6a`) and its farm implementation landed (below) — the group is closed. `MANIFEST.md` pending ranges remain across pathfinding-movement and other areas. **Next:** owner picks the next group (candidates on record: DE port run, tier/cost groups); then read that group's live rows, crosscheck against signed records, draft unsigned, stop for verdict — the pattern that worked for 0033–0035.

# LANDED — ADR 0035 signed + farm spot cycle implemented via build-review-loop, agreement round 4 (2026-12-17)

**Where this stands:** Signed 2026-12-16 on the explicit verdict (manifest Signed, 5 bank rows deleted, areas removed, note `2026-12-16-0035-signing.md`). Farm implementation landed 2026-12-17: build `general`/`opencode-go/muse-ember-1.1` (rust-best-practices+tdd), review `review`/`opencode-go/deepseek-v4.1-flash` (rust-review; OCR attempted 4x in-loop + `make ai-review` at landing — all operationally failed on OCR-sandbox `git grep` timeouts, zero findings obtainable, recorded in the note, never waived silently). Rounds: build1->review1 NOT AGREEMENT (settled-spot freeze blocking) -> build2 stance redesign -> review2 NOT AGREEMENT (invariant guard unscoped, major) -> build3 guard+minors -> review4 AGREEMENT (zero blocking/major).
**Mechanics:** `Task::Gather{spot,spot_food,stance}` + `Return{spot}` (`lib.rs`); spots at footprint eighths `(3/8,3/8),(3/8,5/8),(5/8,1/2)` via `farm_spot_point_of` (`sites.rs:330`); settled-within-one-step-of-stance taking, paused between spots (`step.rs` decide/grant_takes), `FARM_SPOT_FOOD=2`; stance recorded at order/advance/resume/both replans (`motion.rs:236` hoist); conditional hash (`state.rs`, golden pin); old saves refuse (no serde default). Invariant 4 fixture farm branch farmer-scoped, >=2 spot zones after own first take (`tests/invariants.rs:457`); obstructed-spot fixtures (tree own/adjacent tile at tile_centre, man on spot) in `tests/farm.rs`.
**Measured:** probe `crates/sim/examples/farm_probe.rs` seed 7 — HEAD first 78 / never fills in 60k ticks / 0.91s vs landed first 63 / full 585 / deposit 627 / 0.33-0.37s. Suite 702 passed / 10 failed / 21 ignored = baseline-10 subset of the 16 in `2026-12-16-0033-signoff.md`, zero new; six baseline farm-freeze failures flipped green. Buffer/regrowth economy (0.4/s, cap 15) NOT implemented — separate decision, no drift demand measured. Note: `docs/reviews/2026-12-17-farm-spot-cycle.md`.

# LANDED — ADR 0034 speed & collision clock signed: constant speed, pause/past/press, standing bodies (docs-only, no implementation)

**Where this stands:** Six rulings read in `docs/live/pathfinding-movement.md` 2026-12-16 (constant speed; collision by clock; standing body per-search; sub-tile body shape; start-inside re-seed; `last_moved`). Crosschecked against live code the same day. Witnesses: constant speed via `speed.div_exact(tick_rate)` at `crates/sim/src/world/step.rs:703,1355,1662` and `lib.rs:4430`; fixed pauses `PAUSE_ALLY_MS/PAUSE_OTHER_MS` at `lib.rs:69,72` applied `motion.rs:203-212`, timer ticking at `motion.rs:75-78`; past stamp `created >= last_moved` at `lib.rs:3658-3667`; press floor (refuse deeper-only, stop at contact) at `motion.rs:824-851`, no step crosses a standing body at `motion.rs:866-874`; per-search standers at `lib.rs:2085-2149` (moved last tick and since born, else obstacle; just-placed = `last_moved == born`); box-not-disc clearance `ground.rs:23-41` grown by the mover at `geometry.rs:541-549`; start-inside exit to nearest corner hold at `geometry.rs:555-609`; sole `last_moved` stamp at `motion.rs:178`, constructions init `last_moved: born` (`lib.rs:2800`, `seed.rs:312`, `train.rs:256`, `orders.rs:262`, `battle.rs:466`).
**Corrections forced by the crosscheck (draft amended; no code owed):** the absolute no-clamp step clause is superseded by the depth-relative press floor and inclusive touch contact; the drawn HD pause band is superseded by fixed ally/other pauses; discs with octagon shoulders are retired for grown boxes; the twice-clearance ring re-seed is retired for nearest-corner-hold exit; the past stamp survives but no longer licenses stepping through a standing body. Stale pin named: `click_spot` crowd test still asserts pressing inside reach (pre-existing red; press floor is the live rule, the pin belongs to the crowd row).
**Amendment (owner, 2026-12-16):** formation proceeds at the speed of its slowest unit; formation movement is not implemented yet (in code, "formation" is only the moving-mates walk-over exemption) — recorded in the draft's Decision and Evidence, replacing the November catch-up wording.
**Landed:** signed 2026-12-16 on the owner's explicit "sign 0034" instruction, as amended (formation proceeds at slowest unit's speed, not yet implemented). Manifest rows Signed, six bank rows deleted, areas entries removed, live/index regenerated; fresh sign-off note `docs/reviews/2026-12-16-0034-signing.md`. Docs-only: build-review loop not invoked, no probe owed.

# LANDED — ADR 0033 foundations sign-off: ground, passage, and the walk (`e2f941d`, pushed)

**Where this stands:** Drafted in Plan discussion 2026-12-16; crosschecked against live code the same day. Live witnesses: terrain/placement predicates `crates/data/src/map.rs:28-32,79-81`; tile centre `crates/sim/src/lib.rs:1994-2000`; segment step `lib.rs:792-831` (rounded components, one-raw-unit floor per gap axis, zero delta moves nothing, exact landing keeps the spend test); one-plan walk goal `lib.rs:2473-2484`; footprint touch/approach `lib.rs:5085-5127`; eviction `crates/sim/src/world/sites.rs:280-308` (own/allied only, farm exempt); router `crates/sim/src/ground.rs:10-14,325-354` over a solver that always answers Reached/Closest `crates/sim/src/geometry.rs:489-608`, step costs 16/23/25 held as the game's table, not a routing gate.
**Corrections forced by the crosscheck (draft amended; no code owed):** ring-spread crowd assignment is superseded — every man aims at the ordered tile and bodies settle at contact (`sites.rs:732-737`); the early solver bounds/fallback and flat-array tile search are retired — tile search deliberately absent, solver always answers; the hostile-pair step bound is absent from the tree. The two-attempt re-plan caps and tile-only passage were already withdrawn/superseded by the pathing-adoption record.
**Next:** write `docs/adr/0033-ground-passage-and-the-walk.md` signed on the owner's instruction → MANIFEST rows for the 17 foundations rulings + pending-range fix → delete the 17 bank rows → `make decision-index`, regen live files, tools checks → review note with Performance + Stability → repo gates → commit by name, push with the `HOME=/tmp/home` SSH environment. Docs-only: the build-review loop is not invoked and no probe number is owed.

# LANDED — ADR 0031 signed + slice 1 (failed share does not bench worker): success-path stamp only, node memory kept

**Where this stands:** Signed 2026-12-13 (`docs/adr/0031-failed-share-does-not-bench-worker.md`, SIGNED). Slice 1 LANDED via build-review-loop round 2 + final review LAND: RED re-proved fresh (benched 1 worker), GREEN stamp-move in `step_shares`, lib 15/15, policy 5/5, gather_pick 6/6, review `docs/reviews/2026-12-13-0031-failed-share.md` with Performance (3.3s/1.7s, noise-level) + Stability (650-tick retry 20→660 PASS).

# OPEN — pause-timer freeze, seed 7 tick 1646→1650 (manual repro + probe): zero-delta Idle bypass + underfoot waypoint

**Where this stands:** Owner manual repro 2026-12-14 (`git pull; make build; make run` window `config --seed 7`, no orders): at ~tick 1640 one villager with 10 food walking to TC meets another with empty hands returning from TC head-on; neither repaths, both frozen. Probe `crates/sim/examples/probe1600.rs` (untracked, delete before landing) pins the pair: tick 1646 both `WaitBlocked` id 4 `pause=2`, 1647–1648 `Paused`, 1649 second `WaitBlocked` re-arms `pause=2`, 1650+ `Idle` `pause=2` frozen `path=1`. Starters `born 0`; id tie-break works (1646/1649 older id 2 walks, younger id 4 pauses) — same-age staggered-birth hypothesis refuted. Defect is zero-delta `Idle` bypass freezing pause at 2.

**Suspect pair (ranked):** (1) `motion.rs:68-72` zero-delta early-continue runs before paused check `:73-84`, so a paused body whose `motion_of` returns `(0,0)` is recorded `Idle`, `stalled` cleared, pause never ticks; (2) `motion_of` (`lib.rs:4415-4434`) returns `(0,0)` on underfoot waypoint via `step_towards` gap-0 zero, making `walk_the_step:252-258` spend unreachable — `path=1` forever. Trailing: stalled-clear on Idle kills 20-refusal fallback; winner-past leaves loser with spent route; task holds `Return` while paused. Fix must tick pause on zero-delta *and* spend the underfoot waypoint — pause is a timer, not gated on delta.

**Next:** RED pin (paused `Return` with underfoot waypoint resumes within drawn band) → fix in `move_bodies` + ADR draft together → `make ai-review` with Performance + Stability → review `docs/reviews/<date>-<topic>.md` → push by name → delete `probe1600.rs` before landing.

# LANDED — ADR 0030 slice 2: flip + walked-flee + idle, obstruction pause + single error + auto-resume, never cancel (`705bc0c`, pushed)

# OPEN — ADR 0030 signed 2026-12-12, implementation parked until owner requests it

**Where this stands:** ADR 0030 (`docs/adr/0030-construction-repair-seating.md`) signed; sign-off note `docs/reviews/2026-12-12-0030-signoff.md`. No MANIFEST row, no bank deletion (new rule). Landing checklist open; first slice starts only on owner request via build-review-loop.

**Next:** on owner request, slice 1 RED fixtures (ring-kiss construct, yard repair, flip + flee + idle, obstruction pause + single error + auto-resume, farm on-top + single gatherer) then RED→GREEN rounds (max 5), gates per landing checklist, review note with Performance + Stability per slice.

# OPEN — unified touch B follow-ups: forest/water, Return rest-position (next)

**Where this stands:** Buildings Move-only LANDED (`8d08d9f` + react `8ede8ac`, not yet pushed). Forest/water Trunk-wins + water-depth and `Return` walk-to-touch-then-bank with `dropoff` re-prove are next, separately.

**Next:** controller pushes `517167d` + `8d08d9f` + `8ede8ac`; then forest/water slice test-first.

# LANDED — unified touch B, buildings Move-only (`8d08d9f` + react `8ede8ac`)

Face+rounded-corner pillow projection; cut/touch/depth read same pillow; targeted walks defer `reaches()`-finish while advancing; ground clicks inside grown footprint retarget. Kiss: face 4504→4002, corner 7071→5000, ground corner 10770→4000, speed-cap held. Suite 6 pre-existing reds only (east-house flips green, genuine), one-tile gap green. React: blocked-corner + boundary + kind-gate pins, deferral pinned, adjacency/graze documented. Review `docs/reviews/2026-12-11-unified-touch-b.md`. Implement→review→react agreed round 1 (1 of max 3).

# LANDED — delete on sign-off, D240 first (ADR 0028 `3f47d1e`)

Bank row deleted on signed migration; D240 gone (archive 284→283, index 276 rows); `check_shrink` excuses manifest-signed ids only. Review `docs/reviews/2026-12-11-delete-on-signoff-d240.md`.

# LANDED — ADR 0027 amendment signed 2026-12-11 (no jumps, walked ring)

Placement write deleted, walked ring seats, take-gate pair green; reviews `2026-12-11-no-jump-walked-ring.md`; commits `5c04c18`, `8b3300c`.
