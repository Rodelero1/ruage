# ADR 0026: one walk, formation only (DRAFT - owner sign owed)

One walk. Every step to every goal collides the same: box test, refuse the deeper press, pause the higher id, re-plan round.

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
- [ ] Unification lands test-first, full suite green, pre-existing reds named — BLOCKED, see status below
- [ ] `cargo clippy --offline --all-targets -- -D warnings` clean, `cargo fmt --check` clean, review gate passes, review note with Performance + Stability
- [ ] Owner verdict: sign / amend / rework (U38, options priced below)
- [ ] On sign: D52/D52a bank rows deleted per manifest rule; MANIFEST maps D52, D52a to 0026

## Status 2026-12-09: tried, measured, reverted - verdict owed (U38)

The unification was built three ways against the corridor RED, each watched GREEN on the RED, and each reverted for stranding work:

1. Plain-walk arm extended to every task, past bodies included in the scan: corridor RED green, crowd-onto-one-tile merged to 6058 raw against its 8000 footprint (the arm pre-empted the arrival machinery at the goal).
2. Guard and scan unified on one past-independent set: RED and crowd jam both green - and five work-arrival shapes stranded (three gatherers worked 4 of 1200 ticks, carrier sat in Return 2400 ticks, press-in man lost his node, nearer-wall routing flipped, research rally cascades).
3. Terminal proximity band for work targets (arrival owns the band): no change - the stands that starve the arrivals happen mid-route, not at the terminal.

The production file is back at the d4a381c scope with the attempt recorded in its own comment; the corridor grind is pinned ignored in `crates/sim/tests/work_walk.rs` (turns back on with the verdict). The missing half is liveness: the ruled 0024 wait/retarget production slice (all-held flips jam to wait, gather retargets in-radius else waits) is what lets a stood walk stay live. Without it the arm deadlocks work; with it the unification can re-land.

Options for the owner, cheapest first: (A, recommended) land the 0024 wait/retarget slice first, then re-land this arm behind it - the RED pin is cut and waiting; (B) restate the five arrival fixtures to stood-and-wait numbers, blessing the deadlock as the rule - cheap in code, expensive in play (carriers stop coming home); (C) keep D52's work-walk press-through and close this ADR as declined - the corridor grind stays a known defect.
