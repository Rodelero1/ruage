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
