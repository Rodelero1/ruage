# Tier/cost open items — DE, HD, decomp, openaok (2026-12-21)

Question: the three items ADR 0038 (draft) carries open — (A) waypoint substitution,
(B) the search window's per-unit margin and the driver that assembles the high-level
path, (C) re-seating a worker standing on a place another body holds. Sources in the
owner's order: DE binary, HD binary, the samuelcaldas decomp, Zaydme/openaok.
Installs and clones read-only; facts only, no code copied. Clones at
`/tmp/opencode/openaok` (HEAD `3dc1c63`) and `/tmp/opencode/decomp` (HEAD `84f354f`,
blobless; files read via `git show`).

## A — Waypoint substitution (skip a waypoint after 3 unreachable updates)

- **DE (`AoE2DE/AoE2DE_s.exe`, 72 MB, strings): no answer.** A full strings pass
  (287,424 lines) contains none of the HD mover's log lines — no mid-level, smoothing,
  tile-based, faking-it or repathing lines at all; the only waypoint hits are
  scenario/editor/patrol vocabulary. The DE mover was rewritten and its log lines are
  gone, so strings cannot confirm or deny an equivalent counter inside DE.
- **HD (`Age2HD/AoK HD.exe`, strings): the reading stands.** Line 8781 carries the
  substitution arm verbatim ("We won't reach our waypoint either this or the next
  update, but we have a mConsecutiveSubstituteCount count of %d, faking it"), beside
  the reach arms (line 8780). This settles the original's rule as already recorded;
  it does not supply the missing implementation witness in our engine.
- **Decomp (AoC 1.0c / PS2): nothing.** The mover slices
  (`zone_spatial_entity_step_waypoint_motion`, `..._update_motion_step`) are PS2
  assembly or stubs; the PC `unit_action_movement.cpp` is a stub-level slice. No
  substitution counter anywhere read — consistent with the older engine's twin loop
  having no substitute arm.
- **OpenAOK: no counter, by design.** `MovementSystem.cpp` advances the waypoint index
  only when the step reaches it; closed ground triggers a bounded re-plan
  (`kMostReplans = 4`), never a skip. Their own design, not the original's mechanism.

## B — Search-window margin and the high-level driver

- **DE: no answer from strings.** No path-margin or window strings (the only "margin"
  hits are embedded web-resource junk). The `PathingSystem.cpp` module path is present
  in the binary (recorded 2026-12-10), but no margin value is readable this way.
- **HD: ladder confirmed, margin still unread.** The strings carry the per-waypoint
  ladder verbatim ("Looking for a MID-LEVEL path:", "Found a valid mid-level path
  with %d waypoints", "After smoothing, path has %d waypoints", "Looking for a
  STRAIGHT LINE path:", "Looking for a TILE-BASED path:"), and no "margin" string at
  all. The HD pseudo-C corpus the margin call sites were read from
  (`/opt/data/tools/rea/pseudo-aokhd`) is not on this box any more, so the per-unit
  virtual at `+0x12c` cannot be re-read today.
- **Decomp: window storage located, margin source not.** The PC branch of
  `zone_spatial_pyramid_search_bounds.cpp` (`func_001D3EB0`) tests cells against a
  rectangle stored at grid `+0xF4/+0xF8/+0xFC/+0x100`, shifted by level — the window
  exists in the decomp's pyramid grid. `zone_spatial_pyramid_update_rect.cpp` expands
  a rect by one and stamps cells (a different rect). No margin setter or caller
  appears in the slices read; most pyramid files are PS2 assembly or 11-line stubs.
- **OpenAOK: no window exists.** `Pathfinder.h` routes over the whole tile grid
  (regions + A* in `FindPath`/`FindRoute`); searches are budgeted by a caller-visible
  expansion count (`Searched()`), not clipped to a per-unit window. Different design;
  nothing transfers.

## C — A held place is not a place to work from (re-seat)

- **DE: arrival seating already obtained; gather re-seat not found.** The DE arrival
  seat (fifty jittered face candidates refusing held bodies and blocked tiles) was
  read and landed earlier (prior-art 2026-12-10, DE bullet). No DE evidence about
  re-seating a worker mid-work was found this slice.
- **HD: resolver stands, gather caller still missing.** The pseudo-corpus reading
  (`func_002699A0`: step out by the two extents plus 0.01 on a random side, fifty
  tries, refuse a non-zero obstruction query) is a placement rule; no seat-picker
  loop for a gatherer was found in either source then or now. No seat strings in the
  HD binary's string table.
- **Decomp: readable corroboration of the resolver.** `src/unit/unit_action_resolve.cpp`
  carries `func_002699A0` in plain C++: step-out by `ext_self + ext_child + 0.01`,
  random side and offset, map-bounds and terrain-class refusals, obstruction query
  (vtable `+0x3c`) non-zero refuses, fifty attempts, then the write through
  `vtable[75]`. The repo holds no gather-action files at all, so the re-seat caller
  is absent there too.
- **OpenAOK: the analogue exists, and it is theirs.** `WorkerSystem.cpp`
  (`ApproachGround`): a crew's taken places are the working mates' positions, the
  walkers' held goals, and still bodies about the job (room = the greater of crew
  spacing and the two radii). A worker within reach but crowded over a crew mate is
  not arrived — it is routed to the free spot (the "stepping aside" walk); with every
  spot taken it stands by one spacing outside the crew and takes the first spot to
  come free. `MovementSystem.cpp` does the same for point goals (`PlaceRound`: rings
  at 0.7 spacing, four rings, at most four move-ons; workers excluded unless idle).
  Their comments assert the original stands by the same way, but the code is a
  reimplementation's design — a workable analogue, not primary evidence.

## Verdict per item

- **A:** reading settled (HD verbatim), implementation still needs its witness scene.
  No rung removes that need; DE's internal equivalent, if any, is not observable here.
- **B:** still unread in every rung. The decomp adds only where the window is stored.
  The next real read is the HD per-unit virtual's implementations — needs the pseudo
  corpus restored or a fresh REA pass over `AoK HD.exe`.
- **C:** the placement resolver is corroborated in readable decomp C++; a gather
  re-seat loop in the original remains unfound in DE, HD and the decomp alike.
  OpenAOK's crew-spot design is available to adopt as *our* choice, labelled as
  theirs, never as the original's rule. The owner call on reversing the press-in
  fixtures is unchanged.
