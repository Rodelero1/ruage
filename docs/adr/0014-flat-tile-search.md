# ADR 0014 — routes come from the geometric solver

- **D-id alias:** D15 third clause (2026-10-23) — the half parked in ADR 0012's Consequences. Scoping half lives in 0012; this was the search half.
- **Status:** Signed 2026-11-27 as the design record of the geometric router: one solver for every range, no tile grid consulted at route time.

- **Amendment 2026-11-30 (i):** self-contained rewrite per the owner's 2026-11-28 format rule, with the sources crosscheck folded in. No meaning change, no code touched, no re-verdict — except where the crosscheck proved a cite wrong, and those fixes are listed at the foot of the checklist.
- **Amendment 2026-11-30 (ii):** reframed as the added design per the owner (record what was added, not what was deleted): removal narrative purged, live rules kept verbatim, no meaning change.

## Context

The engine plans land routes with one geometric solver for every range: shrink the mover to a point, grow every obstruction box by the mover's own radius, shoot a ray at the goal, walk the hit shape's edge, re-ray per vertex, smooth what survives. No tile grid is consulted at route time. The original game answers the same question with a flat tile search alongside a four-level search, picked per object — the binary reads live in the levels-evidence and movement notes, and the binary remains the source of what it does.

## Decision

Every route comes from the geometric solver: shrink the mover to a point, grow every obstruction box by the mover's own radius, shoot a ray at the goal, walk the hit shape's edge, re-ray per vertex, smooth what survives. An expansion counter has nothing to count here, so there is no budget to tune — the solver's job, never failing the caller, is the Reached-vs-Closest contract: the solver always answers, either "I am there" (Reached) or "I got as close as I could, here is where I stopped" (ClosestPoint). Callers must handle both and never mistake Closest for arrival.

## Evidence

- **Game (rung 0):** `FUN_008007f0` (flat search), estimate `FUN_007ffd10`, neighbour cost `FUN_007ffc80`, budget `FUN_007ffcd0`, trapped-start reseed `FUN_007fb220`, standers inserted per search `FUN_007f9d80`, velocity caps `008a2a30` — the game's answer to the same question; mechanism detail lives in the levels-evidence and movement notes, not here. Ours answers with the solver above.
- **Owner:** full-replacement geometry design, 2026-11-26 (`docs/reviews/2026-11-26-new-way.md`). Functional gates, not the deck's stopwatch: a route never gets stuck and never passes through a blocked area; the deck's 2x/40x numbers are motivational only.
- **Slides (talk note plus the page-cited extract):** the deck's 100-plus-case evolving suite is slides-only — the talk note records the internal million-path harness as theirs, with no artifact anywhere in our tree, and our suite re-derives its described edges (aligned overlap, hole-vs-open, whole-map guard, surrounded-once-then-closest) from our own conformance rows, never copied.

## Consequences

What the design gives the engine, and what it costs:

- **The Reached-vs-Closest contract binds every caller.** A reachable goal is answered at the goal; anything else is answered with Closest, never with silence and never mistaken for arrival. The geometry witnesses live in `crates/sim/tests/geometry_*.rs`.
- **Grown boxes, contact on touch.** Every box is grown by the mover's reach (per-rect `max`, so already-grown lists are never doubled), and touching a face is contact, not collision. That is what keeps units from squeezing where they should not, pinned by the diagonal-thread refusal and the face-contact rules.

Open divergences from the original game (accepted, not corrections — the binary is still right about it):

- **Replays:** recorded in the divergence register as a deliberate divergence — our routes are geometric, so a replay of our game there (or its game here) will not match footstep for footstep.
- **Formations:** crowd pushing and formation movement beyond bump/stop/repath are out of scope for this design (later batch); the deck numbers say nothing about them.

## Sign-off checklist

- [x] Owner verdict (sign / amend / rework): signed 2026-11-27.
- [x] On sign: no bank deletion — the aliased section went at the config-layer sign-off; the budget row migrated at the three-tier sign-off (see `docs/reviews/2026-11-27-signoff-0014.md` and `docs/reviews/2026-11-27-signoff-0015.md`).
- [x] `MANIFEST.md`: alias row + budget-rule row → 0014.
- [x] Amendment 2026-11-30 (i): self-contained rewrite, no meaning change. Body sections carry zero row-number and zero ADR-number mentions; cross-file references restate the rule in one sentence. Crosscheck fixes folded in: body-width gate detail moved to the three-tier retirement (one-sentence rule plus pointer kept here; old "never answered unit routes" phrasing dated as the gate-time defect); coarse cost rows pointed at the three-tier retirement; owner-design label dropped to full replacement; slides suite re-cited to the talk note and the page-cited extract; conformance sentence narrowed to the budget rows, walkability described only as exercising the solver-backed call. Trim 2026-11-30 (owner: cut the old way): Context mechanism detail and Evidence parentheticals reduced to pointers at the evidence notes; replays row moved to the divergence register with a pointer kept here; no meaning change.
- [x] Amendment 2026-11-30 (ii): reframed as the added design (record what was added, not what was deleted): Context/Decision/Evidence de-mirrored from the old search, Consequences rewritten as contract + grown-box rules with the coarse-row and gate storytelling cut (live rules kept verbatim), no meaning change.
- [x] Amendment 2026-11-30 (ii) sign-off: signed 2026-11-30. No bank deletion owed (the aliased section went at the config-layer sign-off); no re-verdict, no meaning change.
- [x] `make decision-index`; regen live files (clean, no new orphans).
- [x] Review note with `## Performance` + `## Stability` (`docs/reviews/2026-11-30-0014-amendment.md`); commit; push.
