# ADR 0014 — The flat tile search is retired; geometry answers instead (superseded by New Way)

- **D-id alias:** D15 third clause (2026-10-23) — the half parked in ADR 0012's Consequences. Scoping half lives in 0012; this was the search half.
- **Status:** Signed 2026-11-27. Signed as the retirement record: the flat search is gone from the engine (deleted in the New Way slice, `aafb740`), and this ADR is the trace of what it was and why it went. It is not a live behavior claim.

- **Amendment 2026-11-30:** self-contained rewrite per the owner's 2026-11-28 format rule, with the sources crosscheck folded in. No meaning change, no code touched, no re-verdict — except where the crosscheck proved a cite wrong, and those fixes are listed at the foot of the checklist.

## Context

The original game plans land routes with a flat tile search alongside a four-level search, picked per object — the binary reads live in the levels-evidence and movement notes. The owner chose geometry end-to-end instead, as a full replacement: one geometric solver for every range, no tile grid consulted at route time. So the flat search is gone from the engine. Nothing below is a claim about the original game — the binary remains the source of what it does.

## Decision

There is no tile search. Every route comes from the geometric solver: shrink the mover to a point, grow every obstruction box by the mover's own radius, shoot a ray at the goal, walk the hit shape's edge, re-ray per vertex, smooth what survives. The budget rule (twenty thousand expansions, best-node answer) retired with the search — an expansion counter has nothing to count in a geometric router. Its job, never failing the caller, is now the Reached-vs-Closest contract: the solver always answers, either "I am there" (Reached) or "I got as close as I could, here is where I stopped" (ClosestPoint). Callers must handle both and never mistake Closest for arrival.

## Evidence

- **Game (rung 0):** `FUN_008007f0` (flat search), estimate `FUN_007ffd10`, neighbour cost `FUN_007ffc80`, budget `FUN_007ffcd0`, trapped-start reseed `FUN_007fb220`, standers inserted per search `FUN_007f9d80`, velocity caps `008a2a30` — mechanism detail lives in the levels-evidence and movement notes, not here. This is what the original game does; we chose not to do it.
- **Owner:** full-replacement geometry design, 2026-11-26 (`docs/reviews/2026-11-26-new-way.md`). Functional gates, not the deck's stopwatch: a route never gets stuck and never passes through a blocked area; the deck's 2x/40x numbers are motivational only.
- **Slides (talk note plus the page-cited extract):** the deck's 100-plus-case evolving suite is slides-only — the talk note records the internal million-path harness as theirs, with no artifact anywhere in our tree, and our suite re-derives its described edges (aligned overlap, hole-vs-open, whole-map guard, surrounded-once-then-closest) from our own conformance rows, never copied.

## Consequences

The engine this file described is deleted: no tile search, no expansion budget, no best-node tail. The conformance budget rows are rewritten as geometry rows — the rule the budget protected (a reachable goal is answered at the goal) stays, the counting is gone. The ground walkability rows exercise the solver-backed route call. The geometry witnesses live in `crates/sim/tests/geometry_*.rs`.

Open divergences from the original game (accepted, not corrections — the binary is still right about it):

- **Replays:** recorded in the divergence register as a deliberate divergence — our routes are geometric, so a replay of our game there (or its game here) will not match footstep for footstep.
- **Formations:** crowd pushing and formation movement beyond bump/stop/repath are out of scope for this design (later batch); the deck numbers say nothing about them.
- **Coarse cost-table rows:** our tiles cannot express the terrain flags those rows need, and there is no cost table any more for them to live in. Those rows belong to the coarse search, so their detail lives in the three-tier retirement, which restates it in full.
- **Body-width gate:** closed by geometry. The old gate refused any width (the hierarchy's answer for unit routes at the time); there is no gate now — every box is grown by the mover's reach (per-rect `max`, so already-grown lists are never doubled), and touching a face is contact, not collision. What the gate was protecting (units squeezing where they should not) is pinned by the diagonal-thread refusal and the face-contact rules instead. The full detail lives in the three-tier retirement, which restates it in full.

## Sign-off checklist

- [x] Owner verdict (sign / amend / rework): signed 2026-11-27.
- [x] On sign: no bank deletion — the aliased section went at the config-layer sign-off; the budget row migrated at the three-tier sign-off (see `docs/reviews/2026-11-27-signoff-0014.md` and `docs/reviews/2026-11-27-signoff-0015.md`).
- [x] `MANIFEST.md`: alias row + budget-rule row → 0014.
- [x] Amendment 2026-11-30: self-contained rewrite, no meaning change. Body sections carry zero row-number and zero ADR-number mentions; cross-file references restate the rule in one sentence. Crosscheck fixes folded in: body-width gate detail moved to the three-tier retirement (one-sentence rule plus pointer kept here; old "never answered unit routes" phrasing dated as the gate-time defect); coarse cost rows pointed at the three-tier retirement; owner-design label dropped to full replacement; slides suite re-cited to the talk note and the page-cited extract; conformance sentence narrowed to the budget rows, walkability described only as exercising the solver-backed call. Trim 2026-11-30 (owner: cut the old way): Context mechanism detail and Evidence parentheticals reduced to pointers at the evidence notes; replays row moved to the divergence register with a pointer kept here; no meaning change.
- [x] `make decision-index`; regen live files (clean, no new orphans).
- [x] Review note with `## Performance` + `## Stability` (`docs/reviews/2026-11-30-0014-amendment.md`); commit; push.
