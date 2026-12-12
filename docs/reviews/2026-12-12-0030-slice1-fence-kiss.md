# 2026-12-12 — ADR 0030 slice 1: outside fence-kiss construction tick (build-review-loop round 2, AGREE)

Slice: non-farm construction work accrues only from the outside fence-kiss — builder centre outside the footprint and gap-to-footprint within his own body radius, no step slack, no tile-adjacency or reach-term rescue. Farm arm untouched (builds from inside by inset). Final leg rides a planned kiss route (wall point) instead of a raw anchor aim; a stale order-time route that fights the overlap step-out is dropped. No position writes; the speed gate owns every leg. Two script expectations re-baselined with tick-level evidence (below), gate untouched.

## What changed (prod + tests)

- `crates/sim/src/world/step.rs`: `Task::Build` non-farm gate `!inside && apart >= radius && footprint_gap(position, site) <= radius` via `body_radius_of`, no hardcode. `TickWork::{drop_routes,kiss_routes}` applied post-movement like the seats; step-out drops the spent route; no-waypoint final leg stands one tick while the kiss route plans, then the waypoint path lands on the kiss exactly (a raw aim straddles: 800 east / 800 west alternate ticks, and stale-route straddle 949 ticks each way, both measured).
- `crates/sim/tests/foundation_model.rs` (+3 pins): one step beyond the kiss accrues nothing; at the kiss accrues; farm on top still accrues. Positions seated from `body_radius_of` + geometry, assertions on `progress()` ticks and `moved <= step` — no tautology, no hardcoded radius.
- `crates/sim/tests/build.rs`: zero-speed D222 rate hands seated at the kiss (they can never walk there); throughput-share measurement intact, 12/12.
- `crates/sim/tests/moving_bodies.rs`: standing builder seated at the kiss so its route survives; `overlap_ticks == 0` with closest-gap printout, 7/7.
- `crates/sim/tests/scenario.rs`, `skirmish.rs`: re-baselined gold expectations only. Trace (seed 7): house tile (21,11) tick 2420, finish ~2955 on both trees; builder idles HEAD (400282,274164) gap 19718 (old tile-adjacency pass) vs slice (416000,264000) gap 4000 == radius; divergent 200 s wood pick nth=3 flips node 21 (22,14) → node 12 (20,15) by distance order (D138); gold never sighted on slice, tick 6620 refusal with bank exactly equal to the opening bank (D148: nothing may use what its player has not scouted). New proof is stronger: refused gold must equal untouched opening gold — partial-bank and refused-while-scouted both fail it.

## Performance (measured)

- RED watched failing on stashed prod (tests in tree, `step.rs` stashed): `non_farm_work_waits_one_step_beyond_the_fence_kiss` FAILED `left: Some(2), right: Some(1)` — old gate accrued where the new gate must not. GREEN on restored prod: 3/3 new pins pass. Kiss + farm pins pass on old gate as the correct superset expectation.
- Kiss geometry: slice builder parks gap 4000 == villager radius 4000 (scenario.rs:193); `moving_bodies` closest axis gap 8000 raw of reach 8000 with 0 overlap ticks.
- Pin suites: foundation_model 14, build 12, moving_bodies 7, fence_yard 4, scenario 31, skirmish 4 — all green (this session, before commit). Full `ruage-sim` suite per review round 2: 27 binaries ok, exactly one red (`click_spot::a_crowd_stands_round_the_unit_that_took_the_spot`) confirmed failing identically on clean HEAD — pre-existing, unrelated.
- `cargo clippy --offline -p ruage-sim --all-targets -- -D warnings` clean; `cargo fmt --check` clean (this session). Workspace-wide clippy not runnable (needs `ab_glyph`, offline env).

## Stability (attacked)

- Stale-route drop races a fresh order-issued route: drop is by entity id and could eat a route planned the same tick the order lands — named, not yet bounded; the kiss route re-plans next tick, so the loss is one tick of aim, not a strand.
- Unreachable kiss: `plan_path` failure or empty route falls through to a stand (`step.rs` kiss arm `_ => {}`) — the builder idles with no error and no retry rhythm named; the wait arm owns the meeting, and enemy-on-site obstruction stays unpinned until a later ADR 0030 slice (landing-checklist RED fixture, not this slice).
- Overlapping-from-outside still refuses work (`apart >= radius` lower bound kept): without it the clear gate refuses, zero accrues, 600-tick deadlock measured in round 1 — the bound is the deadlock guard, not slack.
- Farm guard holds: farm arm untouched, pinned by `farm_work_still_counts_on_top_of_the_plot`.
- OCR standing failure (recorded, not waived): `ocr_health` v1.14.9 `LLM connection check failed ... no valid LLM endpoint configured`; `ocr_review` same endpoint error, `content: []`; `make ai-review` fails at `Makefile:161`. Zero findings available, not zero findings. Review done by reading the diff instead; round-2 review verdict AGREE with no code findings behind the tool gap.
