# Review — ADR 0035 amendment: farm spot cycle, precisely (2026-12-16)

Docs-only amendment to the unsigned draft. Zero `crates/`/`config/`/`tools/` lines
(`git diff HEAD` on those paths verified empty).

## What changed

- Owner supplied the precise model (`graph.png` read this slice): three fixed work spots in a
  centred work zone inside the 3×3 farm footprint — two spots on the left, one at right-middle —
  looped in order (1→2→3), tilling roughly 1–2 food (2–4 s) per spot before stepping on;
  switch driven by draining the spot against the farm's generation (0.4 food/s into a buffer
  capped at 15; generic farmer tills at 0.53 food/s); full carry (10 at base) breaks the loop
  for a straight drop-off trip to the nearest drop edge, and the cycle resumes on return.
  This replaces the draft's vaguer "randomly walks" wording — there is no randomness to model.
- `docs/adr/0035-...md`: Decision invariant 4 now states the three-spot cycle, farm walkable
  for everyone, and the drop-off break/resume; Evidence records the owner-supplied mechanics
  with the wiki centred-square corroboration; Consequences names the owed slice precisely.
- Code facts verified this slice: farm tiles are already walkable floor here (the farm mask is
  all open cells in `solid_tiles`, `crates/sim/src/world/sites.rs:476-478`), so no ground
  change is owed for the cycle; the farmer today stands beside the farm taking at box contact
  (`work_position` building branch, `gather_route`) with no spot state anywhere.
- Owed implementation, scoped in the draft: spot-cycle state in the gather task, switching
  after roughly 1–2 food at a spot with taking paused between spots (acceptance A/B decides
  whether the deeper buffer/regrowth economy is also owed), and the invariant fixture's farm
  bounds. Fixed spots need no RNG stream — determinism risk from the earlier scoping answer
  is gone; spot positions as exact fractions of the footprint remain to be pinned in that slice
  from the diagram's geometry.
- `docs/next-step.md` compact updated. Draft remains unsigned.

## Performance

- Zero engine diff; no probe owed (docs-only). `next_step.py --check` clean (10,976 bytes).

## Stability

- Attacked consistency: Decision, Evidence and Consequences now tell one story (fixed spots,
  walkable farm, drop-off break, implementation owed) — the earlier "randomly walks" phrasing
  survives nowhere; decision-id scan finds ids only in the alias header.
- Attacked scope creep: the buffer/regrowth economy (0.4/s generation, 15 cap) is recorded as
  evidence for *why* spots switch, explicitly not adopted as owed behaviour by this amendment —
  the motion-first slice measures first and only a demonstrated economy drift pulls the deeper
  model in.
- Own errors this slice: none in the edits; the graph's spot coordinates were read as
  approximate fractions from the image and are recorded as diagram geometry, not as measured
  game constants.
