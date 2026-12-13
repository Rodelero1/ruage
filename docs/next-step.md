# LANDED — ADR 0031 signed + slice 1 (failed share does not bench worker): success-path stamp only, node memory kept

**Where this stands:** Signed 2026-12-13 (`docs/adr/0031-failed-share-does-not-bench-worker.md`, SIGNED). Slice 1 LANDED via build-review-loop round 2 + final review LAND: RED re-proved fresh (benched 1 worker), GREEN stamp-move in `step_shares`, lib 15/15, policy 5/5, gather_pick 6/6, review `docs/reviews/2026-12-13-0031-failed-share.md` with Performance (3.3s/1.7s, noise-level) + Stability (650-tick retry 20→660 PASS).

# OPEN — idle-villager jam, seed 7 acceptance (investigation, Phase 1): newborns never assigned, not bump-to-idle

**Where this stands:** 0030 slices 1+2 LANDED (`4d1542a`, `705bc0c`, pushed; reviews `2026-12-12-0030-slice1-fence-kiss.md`, `2026-12-13-0030-slice2-obstruction.md`). Slice 3 (Repair/farm-N/sticky seats) parked until owner orders it. This item is the former "idle-after-bump" question, re-anchored by measurement 2026-12-13: headless seed-7 acceptance census (dumps `/tmp/opencode/dump{T}.csv`, release `ruage-headless`) shows the jam forms at ticks 16000–20000, NOT tick ~1600, and the idle ring is newborn villagers that never receive an order — path=0 at TC-ring spawn tiles — not bump victims. Only id 137 shows a gather→idle-with-carry excursion, and it recovers (Return by tick 26000).

**Evidence (this box, seed 7, acceptance):** idle villager ids per tick: 16000 [] → 18000 [166,167,169] → 20000 [137,167,169,171,172,173,174] → 22000+ stable ring [169,171,172,173,174,176] at (15,17),(15,16),(16,15),(17,15),(15,15),(14,15), carry 0, path 0, never moving again through tick 36000. Home berries (slot 1 ids 101–106) read amount 0.00 by tick 24000. Last engine refusal at tick 16440: entity 2 `no walkable route from (23,19) to (21,15): the target is walled off` — the window the ring forms in. Suspect chain (unconfirmed, no probe yet): `step_shares` (1/s, one move) picks an idle, `nodes_of_slot` finds no known/workable node in TC reach or `start_gather_internal` fails NoPath → `share_moved` stamped (40-tick per-worker block) + `share_failed` stamped (600-tick per-node block) → candidates exhaust → silent `continue` → stable jam with 30 s failed retries. Bump path cleared instead: gatherers hold contact and retry per design (`motion.rs:937-938` — no re-plan goal, `WaitBlocked` + `stalled` count, no Idle arm on the press).

**Also flagged (not attributed):** tick-36000 acceptance now reads `entities=165 players=2` (draw) against the project-process gate (must resolve `players=1`); slice-2 note carried no acceptance numbers, so no A/B exists yet — do not blame the slices without one.

**Next:** confirm the arm with a per-tick probe (which share pass outcome fires for ids 169/171–174: deficit pick vs empty candidate list vs `start_gather` Err), then decide: U-register row if inconclusive, or test-first fix slice if the failure is pinned. DE timeout reads (U33 band 0.1/0.5 s already landed; 153015 destack in `docs/prior-art.md`) stay backup — the jam needs no movement-budget ADR. No `0031-stuck-retry-budget` ADR: the premise (retry-then-idle for walkers) does not match the measured jam (never-assigned newborns).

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
