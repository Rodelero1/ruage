# ADR 0031: a failed share move does not bench the worker (SIGNED)

- **Status:** Signed 2026-12-13. No bank deletion owed (narrowing, not a migration).

## Context

Newborn villagers sit at their town-centre ring spawn tiles and never receive an order. Headless seed-7 acceptance census, dumps every 2000 ticks: no idles at tick 16000, three at 18000, seven at 20000, then a stable ring of six through tick 36000 at the centre-ring tiles, carry zero, path zero, never moving again. Home berries read zero by tick 24000. The last engine refusal in the window is a walled-off route at tick 16440.

The share pass runs once a second and moves one villager toward the under-manned column. Only idle villagers or ones on an over-manned column move, so a player's own orders survive. Candidates come from the town-centre anchor within the worker's own look-around, limited to scouted ground with somewhere to stand. A node that fails is remembered for thirty seconds instead of being retried every second.

Today a failed attempt stamps both sides: the worker is left alone for two seconds and the node is left alone for thirty, then the pass falls through silently. Each failure therefore buys a blind spot on the worker that did nothing wrong. Nothing in the originals auto-assigns economy: an idle villager with nothing known and workable stays idle openly, and the only thing ever written into a met body is the pause timer.

## Decision

A failed share assignment retries instead of going quiet. The worker stays eligible next second; the failing node keeps its thirty-second memory.

The two-second worker stamp is written on the success path only: when the gather order starts, and when a carrying worker is given its return leg with the new work waiting behind it. A start failure writes only the node's thirty-second memory and the refusal, never the worker stamp. An empty candidate list stays a silent pass with no stamp on either side.

What does not change: candidates stay inside scouted ground within the town-centre-measured look-around; every tick's displacement obeys the speed gate on all tasks; no arrival is applied as a position write; a villager with nothing known and workable idles in place, openly. This ordering holds for every slot and every drop alike.

## Considered options

Keep stamping the worker before the attempt: rejected — a failure that benches the worker turns one bad node into a forty-tick blind spot per idle, and the ring above is exactly that blind spot repeating.

Restore movement to clear the jam: rejected — these villagers never walk, so no pause, press, or corridor rule can reach them; movement stays untouched.

Probe only and change nothing: rejected — the census already names the shape and the fix is a one-arm ordering change; a probe alone leaves the jam standing.

Auto-assign to unscouted or unreachable ground to clear the idle count: rejected — an idle with nothing known is the honest state, and clearing the count by sending workers where they cannot work trades an open idle for a hidden refusal loop.

## Consequences

A failed assignment costs the node its thirty-second memory and nothing else: the next second tries the next idle or the next candidate. A successful assignment still costs the worker its two-second window, so the pass keeps its one-path-search-per-second shape. Idle then means nothing known and workable was found, not that a failure penalty went quiet.

## Sign-off checklist (agreement on shape — gates signature)

- [x] Decision states the rule in full sentences: success-path worker stamp, node memory kept, silent empty pass, scouted plus reachable candidates kept, honest idle, universal across slots and drops
- [x] Rejected options named with reason (pre-stamp, movement restore, probe-only, unscouted assignment)
- [x] Consequences named (worker stays eligible, node remembered, idle is open)
- [x] Owner verdict: sign
- [ ] On sign: no MANIFEST row and no bank deletion (narrowing, no D-id maps), live files regen where touched

## Landing checklist (proof — runs per slice via build-review-loop, gates landing not signature)

- [ ] RED fixture watched failing (two idles plus one walled-off node: failed worker stays eligible next second, failed node stays remembered)
- [ ] GREEN behind the same fixture, existing share suite green
- [ ] Full suite green with pre-existing reds only, named
- [ ] `cargo clippy --offline --all-targets -- -D warnings` clean, `cargo fmt --check` clean
- [ ] Review note with `## Performance` + `## Stability` (`docs/reviews/<date>-<topic>.md`), `make decision-index`, `make review-index`

## Status 2026-12-13, signed

Signed by owner 2026-12-13. Implementation lands test-first via build-review-loop after sign, one slice.
