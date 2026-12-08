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

- [ ] RED work-walk fixture watched failing (gather through a stander goes strictly inside)
- [ ] Unification lands test-first, full suite green, pre-existing reds named
- [ ] `cargo clippy --offline --all-targets -- -D warnings` clean, `cargo fmt --check` clean, review gate passes, review note with Performance + Stability
- [ ] Owner verdict: sign / amend / rework
- [ ] On sign: D52/D52a bank rows deleted per manifest rule; MANIFEST maps D52, D52a to 0026
