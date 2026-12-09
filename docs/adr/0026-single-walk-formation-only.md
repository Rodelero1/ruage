# ADR 0026: one walk, formation only (signed 2026-12-09)

One walk. Every step to every goal collides the same: box test, refuse the deeper press, pause the higher id, re-plan round.

- **Status:** Signed 2026-12-09. Deleted 2 bank rows on sign-off: D52, D52a.

## Context

D52 split the walk in two: a `Move` held its last step off an occupied tile while gather, build, return and attack pressed through, because nine gather tests failed when every occupied tile blocked and a villager could not leave a crowded doorstep (D52a). The mechanism behind that split - tile bitset, last-step rule - is retired. What survives is scattered exemptions in the step (`crates/sim/src/world/motion.rs`: crowded scan gating, avoid-list recording for unit-target walks only, the plain-walk anti-penetration arm, seat-holders for target-less walks only). Live reports confirm the cost: gather/build/return walks still pass through standing villagers, stack on them, and arrive by placement teleport (`crates/sim/src/world/step.rs` seats). The 2026-12-08 collision verdict (DE first) says room means re-route round plus bounded pause at contact, no room means stand/pause/re-plan, never push, never ghost. The only exemption the older binary shows is moving formation mates (path-ignore list: moving mates dropped, stopped mate blocks - ADR 0025).

## Decision

There is one walk and one collision rule. The step refuses any landing that presses deeper inside a live body, pauses the higher id, and re-plans round the blocker - regardless of which task ordered the walk. The only bodies skipped are moving mates: members of the same order still moving. Stopped mates block. Work arrival (seats fanning round a node, site or tile) decides where beside the thing, never whether bodies are solid on the way there.

## Considered options

D52 as-is (work presses through): kept crowds reaching work at the price of visible walk-through and stacking; rejected - the game evidence shows the original does not pay it, and the owner reports the stacking as the defect.

Per-task collision tuning (separate rule per Gather/Build/Return/Move): rejected - shallow interface, one exemption per caller, thelocality the single walk buys is lost.

## Consequences

Gatherers leaving a crowded doorstep, two villagers to one tree, a builder to a crowded site: all jam at contact and walk round via seats instead of pressing through. D52/D52a are superseded (mechanism retired, work-goal exemption withdrawn). Formation (`Route.mates`, `is_mate`) is the only special walk.

## Sign-off checklist

- [x] RED work-walk fixture watched failing (corridor gatherer dead centre at tick 204, past ghost after no-room replan + spent-route push; open-lane and stale-route gather pins hold green throughout)
- [x] Unification lands test-first, full suite green, pre-existing reds named (`e9efc73` + `37f9861` + `c482b73`; `--no-fail-fast` 7 pre-existing reds only, corridor RED→GREEN, all-held 1,444→0)
- [x] `cargo clippy --offline --all-targets -- -D warnings` clean, `cargo fmt --check` clean, review gate passes, review note with Performance + Stability (`docs/reviews/2026-12-09-u38a-liveness-first.md` + §Settling)
- [x] Owner verdict: sign 2026-12-09 (U38).
- [x] On sign: D52/D52a bank rows deleted, MANIFEST maps D52, D52a to 0026

## Status 2026-12-09, signed (U38-A landed, D52/D52a deleted)

Three strict unifications were tried against the corridor RED, each watched GREEN on it, and each reverted for stranding work (items 1-3 below); the fourth shape landed:

1. Plain-walk arm extended to every task, past bodies included in the scan: corridor RED green, crowd-onto-one-tile merged to 6058 raw against its 8000 footprint (the arm pre-empted the arrival machinery at the goal).
2. Guard and scan unified on one past-independent set: RED and crowd jam both green - and five work-arrival shapes stranded (three gatherers worked 4 of 1200 ticks, carrier sat in Return 2400 ticks, press-in man lost his node, nearer-wall routing flipped, research rally cascades).
3. Terminal proximity band for work targets (arrival owns the band): no change - the stands that starve the arrivals happen mid-route, not at the terminal.
4. Landed (`e9efc73`, fix pass `37f9861`, settling `c482b73`, review `docs/reviews/2026-12-09-u38a-liveness-first.md` + §Settling): a spent push answers a stopped body even when it reads as past, except on the arrival's own doorstep (a tile and a half round the goal, where seat/wait/retarget own the meeting); the refused-stand 40-count covers route-preserved queues mid-route. Corridor GREEN un-ignored, rotation holds, retargets + depleted green, full suite back to the 7 pre-existing reds. NOT carried over: the `higher_id_pauses` side-effect fix (still red as on main); the doorstep constant is measured, not sourced (same class as U38's UNREAD retarget constants). Cost A/B (§Settling): origin 21.1 s / 16,739 plans / 8,431 repaths vs HEAD 36.4 s / 27,552 / 13,130; `refused`-only is 755 of 62,484 trigger ticks (1.2%), so the wall delta is course divergence, not probe CPU — clause kept, pinned at arm level.

Options for the owner, cheapest first: (A, executed as U38-A and signed) land the 0024 wait/retarget slice first, then re-land this arm behind it - the RED pin is cut and waiting; (B) restate the five arrival fixtures to stood-and-wait numbers, blessing the deadlock as the rule - cheap in code, expensive in play (carriers stop coming home); (C) keep D52's work-walk press-through and close this ADR as declined - the corridor grind stays a known defect.
