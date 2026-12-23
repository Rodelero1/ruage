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

## REA pass over HD (2026-12-22, rea-agents 7.2.0 + Ghidra 12.2)

Setup: the box's installed REA (7.1.0, from the image's `rea-agents@latest`) had no
engine configured. Fetched `rea-agents@7.2.0` via npx and Ghidra 12.2
(`GHIDRA_INSTALL_DIR=/tmp/opencode/ghidra_12.2_PUBLIC`, checkpoint dir enabled).
One `decompile-all` produced 10,851 function files (`/tmp/opencode/hd-pseudo/`)
before hanging on `FUN_0077ef20` (excluded thereafter; a `--resume` with an address
range selected 0 functions, so remaining ranges were decompiled by targeted calls).
HD exe sha256 `cbd10d81…`, image base `0x400000`. No PDB symbols load (functions are
`FUN_` names; class names for the vtables below are unknown).

**B — margin, now traced.** The window setter `FUN_007f0be0` has exactly two call
sites, both in the descent `FUN_007ee980` (on=1 then on=0; margin is its param_7,
point param_4/5 = goal, h param_6). The switch `FUN_008000d0` passes the caller's
margin through as descent param_7 unchanged — except it is **forced to 0 when the
target unit's type class (`+0x16`) is `0x21`**. `h` is the two type `+0x34` radii
summed. Margin sources at the order level, all read in pseudocode:
`FUN_00528650` passes literal 0; `FUN_00533da0` passes 1.0 (`0x3f800000`);
`FUN_00529590`, `FUN_0052ff40` (twice) and `FUN_0052a250` (twice) pass one unit's
vtable slot 75 (`+0x12c`, rendered `+ 300`) return; `FUN_005130d0` passes the
**minimum of slot 75 over the group** (seeded 16.0). Slot 75 resolves by unit-family
vtable (five aligned vtables found by vptr-store scan, patterns cross-checked slot
by slot): family A (`0x9c44bc` base, ctor `FUN_005a7390`, plus derived) returns
**`*(float*)(type+0x154)`** (`FUN_005aabd0`); family B (`0x9e82c0`, ctor
`FUN_008a1350`) returns **0** (`FUN_00439da0`). Action constructors likewise default
their float field from `type+0x154` when passed 0 (`FUN_004a6520`/`FUN_004a6660`).
The dat field NAME at type `+0x154` was not identified, and no writer of it was
found in the corpus read. The mover's own repath margin is the path object's
`+0x20` float: initialized 0 by `FUN_007fd4b0`, installed by `FUN_007ff790`
(param_2 → `+0x20`, param_3 → `+0x24`), propagated path-to-path inside
`FUN_008a4360` (and its older twin `FUN_007f4330`), originating as param_4 of the
high-level installer `FUN_007db2a0` — whose callers were not traced. The mover
passes it to both the descent (param_7) and the flat search (`FUN_008007f0`
arg 6). The high-level driver itself remains unread.

**A — substitution corroborated.** `FUN_008a4360` (2,171 lines): the reach test
(vcall `+0x2c8`) returns 2 (reached) or 1 (next update); otherwise
`2 < in_ECX[0x52]` — the `+0x148` counter, i.e. the third consecutive failure —
takes the same deferred-advance arm as reach-next (`FUN_007ff650` calls). Exactly
the earlier reading; the implementation witness in our engine is still owed.

**C — resolver located, callers classified.** The HD resolver is `FUN_008b5090`
(`stat_obj.cpp`): step-out by the two extents + 0.01 (`param_4[0xd/e] + 0.01 +
param_8/9`), random side/offset, map bounds, terrain-class check, obstruction
vcall (`*param_4 + 0x24`) must be 0, accept vcall (`*param_5 + 0x138`) must be 1,
50 attempts. Its 8 call sites are all step-aside/reposition helpers with the same
shape (resolve → `FUN_008b7540` → stop vcall `+0xe8` → set-position vcall
`+0x38/+0x3c`): `FUN_004a5b40`, `FUN_00816a60`, `FUN_008b4c50`, `FUN_008c47e0`,
`FUN_008c7570` (×2 — player-change shaped: linked and child objects of a player
step aside; class `0xd` branch), `FUN_008c8af0`, `FUN_008ca460`. None is a
gather-action loop. The held-place re-seat for a working gatherer remains unfound
in the original; the press-in fixtures question is unchanged.

## Owner follow-up pass (2026-12-23)

Full evidence: `docs/archive/research/tier-cost-open-items-owner-followup.md` (DE → HD → decomp → openaok, rung per claim; `/tmp` tooling rebuilt after a reboot wipe, targeted decompiles only).

- **Q2 driver — answered (HD, direct).** Order appliers `FUN_0080c650`/`FUN_0080d6d0` assemble a group (`group.cpp`); dispatcher `FUN_007da540` takes an action code and margin float from the first unit whose slot-42 virtual (`+0xa8`) answers ≠ −1, then routes by code to `FUN_007dad40` (margin = slot-42 out-float), `FUN_007dab30` (margin = group `+0x11c` slot-75 minimum), `FUN_007daee0` direct search (all type classes ∈ {4, 0x3a, 0x15, 0x3d}), or the margin-0 installer. Margin sources closed: literal 0; slot-42 float (action-descriptor `+0x24`, or slot-75/1.0 for code `0x68`; family B always −1/0); group-min slot-75; stored group `+0x360` reused on mover repaths (+2.0 on store when a target is present).
- **Q3 field name — `MaxRange`, inferred-strong.** HD Combat loader `FUN_00892120` mapped via genieutils Combat order, anchored by the BaseArmor version-gated byte, BreakOffCombat at `+0x168`, and the GraphicDisplacement triple used as XYZ; dat values 0.0 melee / 4.0 archer. No defining name string exists in HD or DE; duplicate `+0x154` loader read unexplained; ranked alternatives in the follow-up note.
- **Q4 units — closed by dat Type (HD factory, direct).** Family A (returns `type+0x154`): types 50/60/70/80. Family B `0x9e82c0`: type 30 only. Type 40 intermediate; 10/20/25 stub-0; types 40/50 carry zero x1-dat units. C++ class names unknown everywhere.

## Verdict per item

- **A:** reading settled (HD verbatim), implementation still needs its witness scene.
  No rung removes that need; DE's internal equivalent, if any, is not observable here.
- **B:** answered by the REA pass plus the 2026-12-23 owner follow-up above — margin
  sources traced end to end including the driver above `FUN_007db2a0`; the type field
  is `MaxRange` (inferred-strong, no defining string in any rung); families closed by
  dat Type (A = 50/60/70/80, B = 30). Still open: C++ class names, the action-`+0x24`
  dat name, the duplicate `+0x154` loader read.
- **C:** the placement resolver is corroborated in readable decomp C++; a gather
  re-seat loop in the original remains unfound in DE, HD and the decomp alike.
  OpenAOK's crew-spot design is available to adopt as *our* choice, labelled as
  theirs, never as the original's rule. The owner settled this 2026-12-23: no re-seat —
  another man never moves a working villager (foundation step-aside excepted).
