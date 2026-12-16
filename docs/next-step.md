# OPEN — next pathfinding group: villager overlap & the four body rules (docs-only ADR draft, verdict pattern explicit)

**Where this stands:** Five rulings read 2026-12-16 (villager walk-through spec; R1 measured refusals; conformance set apart; first four invariants/seats; second four rules). Witnesses: soldiers-only mates with villagers never mates at `crates/sim/src/world/step.rs:171-206`; arrival seat never reseats a taking man at `lib.rs:3524,3551-3555`; `wall_point`/`footprint_gap` at `lib.rs:5039,5063`; invariants by name in `crates/sim/tests/invariants.rs` (rules 1–7) and `card_age.rs` (rule 8), prerequisites-first at `world/research.rs:14,79`; conformance as own workspace (`Makefile:72-76`, root `exclude`), absent from the pre-commit hook. Corrections forced by the crosscheck (draft amended; no code owed): the walk-through spec landed via the soldiers-only guard plus body-aware replan, not the two measured starvation paths; both R1 deletions stand refused as built, their refined forms landed under the adoption records; seat dealing/re-lay is replaced by press-in plus the arrival seat, with never-reseat-a-worker surviving; the conformance `nearest_reachable` finding is closed by the one-plan walk goal.
**Amendment (owner, 2026-12-16):** invariant 4's farm exception, refined by the owner's diagram (`graph.png`) and timing notes: the farmer cycles three fixed work spots inside the centred work zone of the 3×3 plot (not random pacing), tilling ~1–2 food per spot before stepping to the next; farms are walkable ground for everyone (already true here — farm mask is all floor); full carry breaks the loop for the drop-off trip and resumes it on return. Still owed in its own slice: spot-cycle state in the gather task, the switching rule, and the fixture's farm bounds.
**Next:** on owner direction, read the group's live rows, crosscheck against the signed crowd/pause/movement records, draft the next ADR unsigned, and stop for verdict.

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
