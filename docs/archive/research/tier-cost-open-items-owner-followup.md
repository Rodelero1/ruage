# Tier/cost open items — owner follow-up: Q2 driver, Q3 field name, Q4 unit families (2026-12-23)

Follow-up to `docs/archive/research/tier-cost-open-items.md` (REA pass 2026-12-22) and
ADR 0038 `## Consequences`, which left open: the callers above the high-level
installer `FUN_007db2a0`, the dat name of unit-type `+0x154`, and the class names /
unit lists of the two slot-75 families.

**Source order (owner-fixed, rung recorded per claim):** rung 1 = DE binary
(`AoE2DE/AoE2DE_s.exe`, found at `/projects/ruage/AoE2DE/AoE2DE_s.exe`, 72,176,952
bytes; strings only — no symbols read); rung 2 = HD binary
(`Age2HD/AoK HD.exe`, sha256 `cbd10d81b93601ffb26773d250b7478969da92d70792a40ae423294202e14650`,
image base `0x400000`) plus its dat files under `Age2HD/resources/_common/dat/`
(read-only throughout); rung 3 = samuelcaldas decomp clone
`/tmp/opencode/decomp` @ `84f354f`; rung 4 = Zaydme/openaok clone
`/tmp/opencode/openaok` @ `3dc1c63` (incl. its vendored genieutils dat reader)
and web dat docs (none needed). No code copied from any rung; facts and field
names only.

**Environment note (affects reproducibility, not the evidence):** the previous
session's `/tmp/opencode/hd-pseudo` corpus, Ghidra install and both clones were
gone at the start of this pass (nightly reboot wipe). They were rebuilt:
Ghidra 12.2 (`ghidra_12.2_PUBLIC_20261016.zip`), `rea-agents@7.2.0` via npx with
`GHIDRA_INSTALL_DIR=/tmp/opencode/ghidra_12.2_PUBLIC`,
`REA_GHIDRA_CHECKPOINT_DIR=/tmp/opencode/hd-checkpoint`, targeted
`decompile ram:0x…` calls only (no `decompile-all`; `FUN_0077ef20` hang avoided).
Every HD address below was read by targeted decompile in this pass unless marked
"byte-scan" (python PE scan of `.text`/`.rdata` for `E8` rel32 calls and imm32
references — exhaustive over the section, reproducible from the exe alone).

Evidence levels used: **direct** = read in the cited function/table this pass;
**inferred** = mapping across rungs (e.g. HD numeric type → genieutils name);
**unknown** = searched, not found (negative searches are stated).

---

## Q2 — Who calls `FUN_007db2a0`, and who computes its margin (param_4)?

**Verdict: traced end to end (rung 2, direct).** The high-level driver is the
order-application pair `FUN_0080c650` / `FUN_0080d6d0` feeding a per-order
"group" object, whose dispatcher `FUN_007da540` chooses among four margin
sources. The margin that reaches the path object (`+0x20`, via
`FUN_007ff790`) is one of: literal `0`; a float computed by the unit's
slot-42 virtual from its action descriptor; the group's stored minimum of
slot-75; or — on mover-internal repaths — the margin stored on the group
object itself at `+0x360`.

### The installer, restated (rung 2, direct)

`FUN_007db2a0(this=group, param_1=target unit or 0, param_2=goal x,
param_3=goal z, param_4=margin, param_5, param_6, param_7)` decompiles to a
build of the first path leg followed by `FUN_007ff790(path, param_4,
target_id_or_-1)`, and `FUN_007ff790` stores `param_2 → path+0x20`,
`param_3 → path+0x24` (decompiled this pass; unchanged from the 2026-12-22
read). Byte-scan found exactly **11 `E8` call sites** to `FUN_007db2a0` and no
`E9` tail-jumps or imm32 references: `0x7da693, 0x7da710` (in `FUN_007da540`);
`0x7dacb3` (in `FUN_007dab30`); `0x7dadcd` (in `FUN_007dad40`);
`0x7eab5e, 0x7eb266` (in `FUN_007ea9e0`); `0x7eb4ff, 0x7eb71b` (in
`FUN_007eb280`); `0x80a6a8` (in `FUN_0080a450`); `0x80bffd` (in
`FUN_0080bdd0`); `0x80cfc8` (in `FUN_0080cd00`).

### The group object and its fields (rung 2, direct)

All of `FUN_007da540`, `FUN_007dab30`, `FUN_007dad40`, `FUN_007daee0`,
`FUN_007ea9e0`, `FUN_007eb280` operate on the same `this` (the unit-group
object; the source file is named by an assert string in `FUN_007d9380`:
`…\aoc\source\group.cpp`, lines `0x18e0`/`0x18e2` — rung 2 string in
decompiled code). Fields used below (byte offsets; Ghidra int-index ×4 where
noted): `+0xd0` unit count, `+0xd8` unit-pointer array, `+0xc4` group id,
`+0xe0` order stamp, `+0xf4` flag (int-index `[0x3d]`), `+0x11c` stored
group-min slot-75 (int-index `[0x47]`), `+0x34c` target id, `+0x350` mode,
goal triplet `+0x354/+0x358/+0x35c` (x/y/z from the target-position virtual
`+0x250`), **`+0x360` stored margin float**, `+0x364` target radius magnitude
`sqrt(type+0x34² + type+0x38²)`, `+0x33c` action code.

### The driver chain (rung 2, direct)

1. **Order entry.** `FUN_0080c650(param_1)` and `FUN_0080d6d0(param_1)` are
   near-identical order appliers over a 0x14-byte order struct (`+0x4`,
   `+8` order-kind byte, `+0xc/+0x10` goal floats). Each resolves/creates one
   group per player list (`FUN_0072c4f0` lookup, else `FUN_0072c600(1)` new
   group), adds its units (`FUN_007d7f50(unit,-1,0)`), finalises the group
   (`FUN_007d9380(0)`, `FUN_007e8f60()`), then calls the dispatcher:
   `FUN_007da540(target_from_FUN_0080df80(order), goal_x, goal_z)` at
   `0x80c82f` / `0x80d88f` respectively (byte-scan: these are the only two
   `E8` callers of `FUN_007da540`). The two functions differ in group-reuse
   conditions (count-match handling); which order kinds route to which is
   **unknown** (not read this pass).
2. **Dispatch.** `FUN_007da540` loops the group's units (skipping nulls and
   units with `*(float*)(unit+0x34) < 1.0`) calling each unit's **slot-42
   virtual (`+0xa8`)** as `(target, goal_x, goal_z, 0, &local_c)` until one
   returns ≠ −1. That return is an action code; `local_c` is a float out-param
   (initialised 0). Then:
   - if `FUN_007d8400() == 1` — every unit's type class
     (`*(short*)(type+0x16)`) ∈ {4, 0x3a, 0x15, 0x3d} (decompiled; return 0 on
     the first unit outside the set) — it calls `FUN_007daee0(code, target,
     goal_x, goal_z, local_c)` instead of the installer path. `FUN_007daee0`
     is **not** an installer: it runs the flat search `FUN_008007f0` (margin =
     its arg 6) or the descent `FUN_007ee980` (margin = the float after the
     radius-sum `h`) directly, and stores the margin at group `+0x360`
     (= `param_5`, or `param_5 + 2.0` when a target unit is present).
   - else, by action code (switch decompiled; fall-through verified by
     `instructions` at `0x7da710`→`0x7da732`, no jump):
     - code `−1` (no unit supplied one): `FUN_007db2a0(…, margin=0, …)` at
       `0x7da693`, then shared tail (jump `0x7da698 → 0x7da737` confirmed).
     - code `1`: `FUN_007db2a0(…, margin=0, …)` at `0x7da710`, **then falls
       through** into `FUN_007dab30(target, goal_x, goal_z)` at `0x7da732`.
     - codes `{7, 9, 0x68, 0x7d}`: `FUN_007dab30(target, goal_x, goal_z)`.
     - codes `{3, 5, 0xc, 0x65, 0x69, 0x6a, 0x6e, 0x6f, 0x84, 0x88}`:
       `FUN_007dad40(code, target, goal_x, goal_z, local_c)`.
     - default: nothing (tail only).
   - tail: if final code == 1, `FUN_007e94a0()`.
3. **The two installers-by-proxy.**
   - `FUN_007dad40(code, target, x, z, margin_float)`: calls
     `FUN_007db2a0(target, x, z, margin_float, 0, 1, 0)` unchanged, then stores
     goal + margin at `+0x354/+0x35c/+0x360` — margin stored **unmodified**
     when target is null, **`margin_float + 2.0`** when a target unit is
     present (decompiled). Its only other caller (byte-scan) is
     `FUN_00816250` at `0x816449`: `FUN_007dad40(0x2713, target,
     *(target+0x3c), *(target+0x40), 0)` — action code 10003, **margin
     literal 0**, goal = target's own position fields. So that order kind
     always installs margin 0.
   - `FUN_007dab30(target_handle, x, z)`: resolves the target unit
     (`FUN_007e5ba0`), resets group goal/margin fields, then — only if
     `group+0xf4 == 0` both before and after the filter pass
     `FUN_007e4520(target)` — takes `margin = group+0x11c`; otherwise margin
     stays 0 (local initialised 0). It stores that margin at `+0x360` **and**
     passes it to `FUN_007db2a0(target, x, z, margin, 0, 0, 0)` at `0x7dacb3`.
     Other callers (byte-scan): `0x7d99f5` (`FUN_007d9380`, group finaliser,
     when group state transitions `+0xcf == 9` via `[0xda]` flip),
     `0x7eaeef/0x7eaf63` (in `FUN_007ea9e0`), `0x7eb549` (in `FUN_007eb280`),
     `0x80abb9` (in `FUN_0080a950`, an order applier passing the target unit's
     own position as goal).
4. **Mover-internal repaths (not origins).** `FUN_007ea9e0` (call at
   `0x7eab5e`: margin = stored `group+0x360`, goal = stored `+0x354/+0x35c`;
   call at `0x7eb266`: margin = 0) and `FUN_007eb280` (call at `0x7eb71b`:
   margin = stored `+0x360`; call at `0x7eb4ff`: margin = 0) re-install paths
   reusing the stored margin from step 3. Byte-scan: each has exactly one
   direct caller (`0x7ea4b4` / `0x7ea4bb`, adjacent calls in one containing
   function — the mover update dispatcher; its identity beyond that is
   **unknown** this pass). The three remaining installer callers
   (`FUN_0080a450` @`0x80a6a8`, `FUN_0080bdd0` @`0x80bffd`,
   `FUN_0080cd00` @`0x80cfc8`) all pass **margin 0**.

### Who computes the margin — the four sources, closed (rung 2, direct)

1. **Literal 0** — dispatcher no-action and code-1 arms; `FUN_00816250`'s
   direct `FUN_007dad40` call; the three `0x80xxxx` batch callers above;
   dab30 whenever its `+0xf4` gate fails.
2. **Slot-42 out-float** (the `local_c` handed to `FUN_007dad40`, and to
   `FUN_007daee0` in the all-{4,0x3a,0x15,0x3d} mode). Slot 42 resolves to
   `FUN_004b00f0` on every family-A vtable and on the type-40 vtable
   `0x9b4234` (vtable reads below), and to `FUN_0088b2d0` on family B
   `0x9e82c0` and the type-10/20/25 vtables. `FUN_0088b2d0` is two
   instructions of behaviour: `*out = 0; return -1;` (decompiled) — family-B
   units therefore never supply an action code or a margin, and a group of
   only such units takes the code-−1 arm (margin 0) or the `FUN_007daee0`
   arm with margin 0. `FUN_004b00f0` (decompiled) computes:
   `action = (**(*(type+0x118)) + 4)()` — the object pointed to by type
   `+0x118`, its virtual slot 1; if `action != 0`, the returned code is
   `*(short*)(action+6)` and the out-float is `*(float*)(action+0x24)`,
   **except** when the code is `0x68`, where the out-float is this unit's
   slot-75 value, or `1.0` under the target-class/player condition in the
   code (target type class ∉ {3, 0x34} or `*(float*)(player+0x3c+0x70) > 1.0`
   — Ghidra's comma expression; read as written). If the unit's own action
   is null and `*(char*)(type+300) != 0`, it searches the owning player's
   unit list for a unit with the same type class, same byte `+4`, same byte
   `+300` (type `+0x12c`) and a non-null action, and adopts that action's
   code/float. Otherwise returns −1 with out-float 0. **What action-object
   `+0x24` is named in the dat is unknown** (see Q3 neighbours; the action
   descriptor is reached via type `+0x118`, itself set from a per-type table
   in the loader, `FUN_0088e960`).
3. **Group minimum of slot-75** (`group+0x11c`), computed by the group
   finaliser `FUN_007d9380(group.cpp)`: int-index `[0x47]` (byte `+0x11c`) =
   minimum over the group of slot-75 (`+300` decimal = `+0x12c`, slot 75),
   alongside `[0x48]` max-positive, `[0x49]` max, `[0x4a]` min-positive of
   the same virtual (decompiled). This is the same group-minimum shape the
   2026-12-22 pass found at order level (`FUN_005130d0`, seed 16.0); here it
   is a stored group field. `FUN_007dab30`'s gate filter `FUN_007e4520`
   itself uses slot-75: a unit stays in the group iff
   `slot75(unit)² >= boxdist²(unit, target)` where boxdist is from
   `FUN_008b2f60` (decompiled: `dx=|tx−x|−r_x(unit)−r_x(target)` clamped ≥0,
   same for z, squared sum; `FUN_008b2f30` is its this-unit wrapper);
   units failing the test are removed (`FUN_007e4650`) and given slot-41
   (`+0xa4`) with the target's position fields `+0x3c/+0x40/+0x44`.
4. **Stored group `+0x360`** — written by `FUN_007dab30` (source 3 or 0),
   `FUN_007dad40` (source 2, +2.0 if target present), `FUN_007daee0`
   (source 2, +2.0 if target present); read back by `FUN_007ea9e0` /
   `FUN_007eb280` repaths. The `+2.0` is applied **only to the stored
   repath margin**, never to the margin installed at order time — the two
   can differ by exactly 2.0 for the same order.

### Negative results by rung (required)

- **Rung 1 (DE): nothing readable.** `strings` over `AoE2DE_s.exe` this pass:
  `…\Aoc\Source\Game\Map\PathingSystem.cpp` present; `&search_radius` /
  `&work_rate` present (same named-field mechanism as HD, see Q3); every
  `margin` hit is UI/layout vocabulary (`NineSliceMargin`, XAML `Margin=…`);
  no mid-level/high-level mover log lines, no margin value. DE dat
  (`AoE2DE/AoE2DE.dat`) was not parsed in this pass. Consistent with the
  prior 287,424-line string pass recorded 2026-12-21.
- **Rung 3 (decomp @84f354f): no equivalent dispatcher or margin setter
  found.** Searched `src/`+`include/` for `margin`, `0x360`/`864` field
  writes, `search_radius` (only hit: the decomp authors' own filename
  `zone_spatial_pyramid_search_radius.cpp`, not a dat field). The pyramid
  window storage located in the earlier pass (grid `+0xF4..+0x100`) is the
  only window evidence there; most mover/pyramid slices are PS2 assembly or
  stubs (prior pass).
- **Rung 4 (openaok @3dc1c63): no window exists to compare.** Whole-grid
  routing: `FindPath`/`FindRoute` over the tile grid with caller-visible
  expansion budget `Searched()` (`src/pathfinding/Pathfinder.h:45,66,74`);
  `margin` grep hits are unrelated (AI town margin, farm-spot inset,
  renderer culling).

**Unknowns left in Q2:** which order kinds route to `FUN_0080c650` vs
`FUN_0080d6d0`; the containing function of the `0x7ea4b4/0x7ea4bb` mover-update
calls; the dat name of action-descriptor `+0x24`; the meaning of the
`FUN_007dad40` code `0x2713` (10003) passed by `FUN_00816250`; why the stored
repath margin adds 2.0. None of these block the margin-origin chain above.

---

## Q3 — Name of the unit-type float at `+0x154`

**Verdict: `MaxRange` — inferred (strong), not quoted from an HD string.**
No rung contains a defining name string for this field (negative searches
below). The identification rests on a rung-2 loader mapping anchored at both
ends, cross-checked against rung-4 field order and rung-2 runtime layout.
Owner replication needs the behaviour, which is stated precisely; the name
itself should be treated as the best-supported candidate, with the
alternatives listed at the end.

### What the field does (rung 2, direct — all reads of `type+0x154`)

`type = *(unit+0xc)`; the float is `FUN_005aabd0` (slot 75 on family A):
`return *(float*)(*(int*)(this+0xc) + 0x154);` (decompiled). Observed uses:

- Order margin: group-minimum (Q2 source 3), action-0x68 out-float (Q2
  source 2), and per-unit slot-75 at order level (2026-12-22 pass).
- Group filter threshold: `FUN_007e4520` keeps a unit in the group order iff
  `slot75² ≥ boxdist²(unit,target)` (Q2 source 3).
- Attack-range-like gates in family-A methods:
  - `FUN_005a7b80`: passes `type+0x154 + sqrt(type+0x34²+type+0x38²) + 2.0`
    as a range argument to `FUN_0089e810(…, that, in_ECX[99], 0)`; then, only
    if `type+0x154 > 1.0` **and** `type+0x158 > 0.0`, scans the tile square
    `param ± type+0x158` (extended by 2) for other units.
  - Action constructors `FUN_004a6520` / `FUN_004a6660` (decompiled): when
    their float parameter is passed 0, the action object field `[0x13]`
    defaults from `type+0x154`; sibling defaults in the same pattern come
    from `type+0xec` (or `+0xe8`), `type+0x13c`, `type+0x18`; and
    `FUN_004a6660` additionally gates a target-replacement branch on
    `type+0x158 > 0.0`.

### The HD loader (rung 2, direct)

Unit-type deserialisation is a chain on the type object (`this`), each link
setting a type tag byte and template-copying its block from
`table[*(short*)(this+0x12)]` before reading the stream (stream read =
virtual `+0xc` on the reader object, `(reader, dest, size)`; verbatim in
`instructions` for `FUN_00892120`):

- `FUN_008964f0` — tag `0x1e` (30) at `this+1`; Moving block (template copy
  from `+0xf0…`, stream read at `this+0x3c`).
- `FUN_0088e960` — tag `0x28` (40) at `this+4`; Action block `+0x118..+0x138`:
  `*(this+0x118) = table_ptr[type_index]` (the action object slot 42
  dereferences), then **named reads** via `FUN_00432150(…, "&search_radius",
  …, this+0x120)` and `(…, "&work_rate", …, this+0x124)` — the only two
  named unit-dat fields in the binary (below).
- `FUN_00892120` — tag `0x32` (50) at `this+4`; Combat block. Stream reads in
  file order (dest, size): `+0x140` short (1 byte instead if dat version
  `< 11.52`, compared against global `0xaae3e8` / constant at `0x9e7c00`),
  count `+0x148` + array `+0x14c`, count `+0x142` + array `+0x144`,
  `+0x160` int, **`+0x154` float**, `+0x166` short, `+0x164` short,
  `+0x150` short, **`+0x154` float again**, `+0x158` float, `+0x178` int.
  The duplicate `+0x154` read is real machine code (dest pointer computed at
  `0x8925ba`, saved, reused verbatim at `0x8926e8`; `instructions` verified) —
  the second value overwrites the first in the same pass. **Why the HD
  format carries two floats destined for the same field is unknown**; it is
  flagged here rather than smoothed over.
  Template-copy layout of the same block (sizes): `+0x13c` int, `+0x140`
  short, `+0x142` short, `+0x144` ptr, `+0x148` short, `+0x14c` ptr,
  `+0x150` short, `+0x154` float, `+0x158` float, `+0x15c` byte, `+0x160`
  int, `+0x164` short, `+0x166` short, `+0x168` byte, `+0x16a` short,
  `+0x16c/+0x170/+0x174` float triple, `+0x178` int, `+0x17c/+0x17e` short,
  `+0x180/+0x184/+0x188` int.

### Mapping to dat field names (rung 4 names on rung-2 layout, inferred)

genieutils (openaok vendored) `unit::Combat` declaration/serialise order
(`third_party/genieutils/include/genie/dat/unit/Combat.h:40-85`,
`src/dat/unit/Combat.cpp:59-108`): BaseArmor (short; byte pre-11.52 —
matches the HD version gate exactly), Attacks (count+array of 4-byte
pairs), Armours (count+array), DefenseTerrainBonus (short),
BonusDamageResistance (float, **only GV ≥ C16 / DE 20.01** per
`Combat.cpp:81-83`), **MaxRange (float, `:61`)**, **BlastWidth (float,
`:67`)**, ReloadTime (float, `:70`), ProjectileUnitID (short, `:73`),
AccuracyPercent (short), BreakOffCombat (byte, `:79`), FrameDelay (short),
GraphicDisplacement XYZF (float triple, `:85`), BlastAttackLevel (byte),
MinRange, AccuracyDispersion, AttackGraphic, Displayed*.

Anchors pinning the HD layout to that order (sizes + positions):
`+0x140` short with the `<11.52` byte variant = BaseArmor; the two
count+4-byte-array pairs = Attacks/Armours; `+0x150` short after the arrays
= DefenseTerrainBonus; `+0x168` byte after two shorts (`+0x164/+0x166`) =
BreakOffCombat (dat order ProjectileUnitID, AccuracyPercent,
BreakOffCombat); `+0x16c/+0x170/+0x174` float triple = GraphicDisplacement
— independently confirmed by `FUN_005a7b80`, which uses exactly those three
floats as a rotated XYZ offset. Between DefenseTerrainBonus (`+0x150`) and
ProjectileUnitID (`+0x164`) the dat order has three floats; HD runtime has
`+0x154` float, `+0x158` float, `+0x15c` byte, `+0x160` 4-byte field. For an
HD-era (pre-C16) dat the first of those floats is MaxRange, the second
BlastWidth. Cross-checks from behaviour: `FUN_005a7b80`'s `+0x154 > 1.0`
(ranged-only gate) and `+0x158 > 0.0` (splash-area gate) read naturally as
MaxRange/BlastWidth; the action-ctor default and slot-42 `0x68` out-float
reading a weapon range as an order margin also cohere. Dat values (rung-2
file `empires2_x1_p1.dat` read with the rung-4 genieutils reader in this
pass; `empires2_x2_p1.dat` crashed this reader version — short-read, not
searched further): villager (id 83) MaxRange 0.0, knight (38) 0.0, militia
(93) 0.0, archer (4) 4.0; across civ 0, type-70 units 83/255 have
MaxRange > 0, type-80 36/181, type-60 (missiles) 94/96.

### Negative searches for a defining name (required)

- **HD binary (rung 2):** every `&[a-z_][a-z0-9_]*` string in the exe was
  enumerated (85 hits) with its `.text` imm references. The only unit-dat
  field names are `&search_radius` (ref `0x88eb38`, in `FUN_0088e960`) and
  `&work_rate` (ref `0x88eb9a`). No name string exists for `+0x154`.
- **DE binary (rung 1):** same two names present (`&search_radius`,
  `&work_rate`, plus unprefixed copies in strings); no other dat field
  names found by the searched terms (`search_radius`, `work_rate`,
  `PathingSystem`, `margin` — margin hits are UI only).
- **Decomp (rung 3):** no named unit-type field at offset 340 (0x154).
  `UnitTypeInfo` in `include/tactical_ai_unit_command.h:41-42` covers the
  whole region with `pad10[408]` up to `m_class_flags` at 424 (0x1a8).
  `m_float154`/`m_field154` in `include/trade_action_load.h` /
  `trade_action_route_advance.h` belong to action/mover *instance* structs,
  not the unit type. Neighbourhood corroboration only: the decomp's
  `get_blast_radius` reads a float at proto `+0xFC` in the AoC layout
  (`src/unit/unit_action_build_77a0.cpp:43-46`) — a blast float in the same
  neighbourhood of the type struct, offset shifted by build.
- **Openaok/genieutils (rung 4)** is the source of the name `MaxRange`
  itself (above); no HD/decomp/decompilation source names it.

### Candidates, ranked

1. **MaxRange** (adopted above): first combat float after
   DefenseTerrainBonus in pre-DE dat order; matches every behavioural gate
   cited. Evidence: inferred-strong.
2. **BonusDamageResistance**: occupies the slot before MaxRange in DE-era
   order (`Combat.h:58`), but genieutils reads it only for GV ≥ C16
   (`Combat.cpp:81-83`), i.e. absent from HD/TC dat files; and a damage
   multiplier would not explain the `> 1.0` gate or range arithmetic in
   `FUN_005a7b80`. Evidence: weak.
3. **BlastWidth** (if the pair were shifted by one float): the `+0x158 > 0`
   splash gate in `FUN_005a7b80` would then sit on ReloadTime, which fits
   nothing observed. Evidence: weak.
4. **DisplayedRange**: last float of the Combat block in genieutils
   (`Combat.h` Displayed* group); HD runtime neighbours (GraphicDisplacement
   triple immediately after) exclude a late-block position. Evidence:
   weakest.

**Unknowns left in Q3:** the defining-source quote does not exist in any
rung searched; the duplicate `+0x154` loader read is unexplained; the
`+0x15c` byte and `+0x178` int identities were not pinned. If the owner
wants certainty over inference, the remaining rung is the HD dat loader's
schema table at `DAT_009ae6b0` (named-read table used by `FUN_00432150`) —
its entries are data, not strings, and were not decoded this pass.

---

## Q4 — Which units belong to family A (returns `type+0x154`) vs family B `0x9e82c0` (returns 0)?

**Verdict: the lists are recoverable exactly, by dat Type (rung 2 factory,
direct).** Class-name labels (C++ class names) are **unknown** — the HD exe
has no PDB symbols loaded (functions are `FUN_*`), and no rung names these
classes. The Type *numbers* are HD-direct; the English names in brackets are
the genieutils dat enum (rung 4, `third_party/genieutils/include/genie/dat/Unit.h:47-75`),
mapped by number — inferred.

### The factory (rung 2, direct)

Top-level `FUN_008d21e0(out, char type, …, …)` (no direct `E8` callers —
byte-scan; referenced once in `.rdata` at `0x9ebf50`, i.e. called through a
vtable slot): type `'F'` (0x46=70) → `operator_new(0x1e0)` + `FUN_008c2c10`;
type `'P'` (0x50=80) → `operator_new(0x290)` + `FUN_008b9a60`; otherwise
`FUN_008af9e0` switches on the same byte: 10, 20 (0x14), 25 (0x19), 30 (0x1e),
40 (0x28), 50 (0x32), 60 (0x3c), each `operator_new(size)` + one constructor
call (all decompiled this pass).

| dat Type | ctor (rung 2) | final vtable | alloc | slot 75 (`+0x12c`) | slot 42 (`+0xa8`) |
|---|---|---|---|---|---|
| 10 [EyeCandy] | `FUN_008b12b0` | `0x9eab30` | 0xc0 | stub `FUN_00439da0` → 0 | stub `FUN_0088b2d0` → −1/0 |
| 20 [Flag] | `FUN_0088b130` | `0x9e7328` | 200 | stub → 0 | stub → −1/0 |
| 25 [Doppelganger] | `FUN_0088bc10` | `0x9e76bc` | 0xf0 | stub → 0 | stub → −1/0 |
| **30 [Moving]** | `FUN_008a1560` | **`0x9e82c0` (family B)** | 0x150 | stub → 0 | stub → −1/0 |
| 40 [Action] | `FUN_004aff20` | `0x9b4234` | 0x160 | stub → 0 | **`FUN_004b00f0`** (A impl) |
| **50 [Combatant]** | `FUN_005a7390` | **`0x9c44bc` (A base)** | 0x198 | **`FUN_005aabd0` → `type+0x154`** | `FUN_004b00f0` |
| 60 [Missile] | `FUN_0089e520` | `0x9e7f40` | 0x1a8 | A impl | A impl |
| 70 [Creatable] | `FUN_008c2c10` | `0x9eb5d0` | 0x1e0 | A impl | A impl |
| 80 [Building] | `FUN_008b9a60` | `0x9eb090` | 0x290 | A impl | `FUN_004b00f0` |

Vtable slots read directly from `.rdata` this pass (slot 75 = `vtable+0x12c`,
slot 42 = `vtable+0xa8`); an exhaustive `.rdata` scan for slot-75 =
`FUN_005aabd0` with a plausible slot-0 found **exactly four** vtable starts:
`0x9c44bc, 0x9e7f40, 0x9eb090, 0x9eb5d0` — the family-A list is closed.
The stub `FUN_00439da0` (return 0) appears at slot 75 of 60 `.rdata` words;
it is a shared default, so "returns 0" alone does not identify family B —
the vtable `0x9e82c0` identification comes from the factory, above.

So, answering the question as posed: **family A (returns `type+0x154`) =
dat types 50, 60, 70, 80** (combatant/missile/creatable/building-shaped
units — in practice the units that fight, shoot, are trained, or are
buildings); **family B `0x9e82c0` (returns 0) = dat type 30 only**
(moving-shaped units: dead/fish/bird-type bodies per the rung-4 enum
comment at `Unit.h:60`). Two nuances the posed dichotomy misses, both
direct:

- **Type 40** sits between them: slot 75 returns 0 (stub on `0x9b4234`),
  but slot 42 is the family-A implementation `FUN_004b00f0`, so type-40
  units *do* supply action codes and action-descriptor margins to the
  dispatcher (Q2 source 2), while contributing 0 to slot-75 aggregates.
- **Types 10/20/25** also return 0 at slot 75 with the stub slot 42; they
  are outside both named families but behave like B for margin purposes.

### Hierarchy (rung 2, direct, ctor chains)

`FUN_008a1350` sets vptr `0x9e82c0` (family B base class) after calling
`FUN_0088b070`; `FUN_004afe50` calls it and overwrites vptr `0x9b4234`
(type-40 class); `FUN_005a72d0` calls `FUN_004afe50` and overwrites vptr
`0x9c44bc` (A base) — while `FUN_005a7390` reaches the same A-base vtable
via `FUN_004aff20` (which itself sets `0x9b4234`); `FUN_0089e520` calls
`FUN_005a7390` → `0x9e7f40`; `FUN_008c2c10` calls `FUN_005a7390` →
`0x9eb5d0`; `FUN_008b9a60` calls `FUN_008c2c10` → `0x9eb090` (an alternate
building ctor `FUN_008ba040` via the same `0x9eb090`, allocated by
`FUN_008cc5e0` with `operator_new(0x290)`). I.e. **family B's class is a
base class of family A**, not a sibling: B ⊂ A's ancestry, and type-40's
class is the intermediate. Pool creators exist for the pure B and type-40
objects (`FUN_008955f0`: get-or-create via `FUN_00735680(byte)`, else
`operator_new(0x150)` + `FUN_008a1350(…,1)`; `FUN_0088dcb0`: same shape,
`0x160` + `FUN_004afe50`) — byte-scan found **no direct callers**; both are
referenced only from `.rdata` (`0x9e7d0c`, `0x9e7a58`), i.e. invoked through
vtable slots whose owning classes were not identified this pass.

### Dat presence and per-unit values (rung 2 file, rung-4 reader)

Counting `empires2_x1_p1.dat` units by Type (genieutils dump this pass, all
civs): type 10: 356, 20: 297, 25: 19, 30: 2860, 60: 1824, 70: 4179, 80:
3404 — and **types 40 and 50 carry zero dat units**. The factory cases for
40/50 therefore serve runtime-created objects (scenario/editor/internal),
not dat-defined unit lines; every dat-defined fighting/trained/building
unit (types 60/70/80) is family A, and every dat-defined moving/dead/fish
unit (type 30) is family B. Per-unit `type+0x154` values under the Q3
identification (= MaxRange, rung-4 names on rung-2 dat): melee family-A
units read 0.0 (villager, knight, militia examples above), archers 4.0 —
i.e. the family-A margin is 0 for melee units and the weapon range for
ranged ones; family-B units contribute 0 regardless of their dat values.

### Cross-checks and negatives

- **Decomp (rung 3):** no class hierarchy naming these families was found.
  Its `Unit` struct in `include/tactical_ai_unit_command.h` declares 218
  virtuals with only slot 53 named (`GetActionTarget`); slot 75 there is
  `vfn_75`, unnamed. `UnitTypeInfo` (`:41-42`) is padding over the region.
  Searched `include/`+`src/` for slot-75/0x12c equivalents and unit-class
  names — nothing corresponding. Evidence level for decomp correspondence:
  **unknown**.
- **DE (rung 1):** no symbols/strings naming the families were found
  (strings searched: `search_radius`, `work_rate`, `margin`,
  `PathingSystem` — see Q2). DE class structure: **unknown**.
- **Openaok (rung 4):** its runtime entities are ECS components, not these
  classes; its genieutils `Unit::Type` enum (`Unit.h:47-75`) supplied the
  bracketed names above and nothing about HD runtime classes.

**Unknowns left in Q4:** the C++ class names for all nine vtables (directly
unrecoverable from this exe — no PDB loaded; any name would be a guess and
is therefore not offered); which manager vtables hold the pool creators
`FUN_008955f0`/`FUN_0088dcb0` and the top factory `FUN_008d21e0`
(`.rdata` refs `0x9e7d0c`/`0x9e7a58`/`0x9ebf50` not resolved to owners);
why two ctor cores reach `0x9c44bc`. The unit-type lists themselves, per
the factory, are closed.

---

## Summary of verdicts

- **Q2 (driver): answered (rung 2, direct).** Order appliers
  `FUN_0080c650/FUN_0080d6d0` → group assembly/finalisation
  (`FUN_007d9380`, group.cpp) → dispatcher `FUN_007da540` → installer
  `FUN_007db2a0` (via `FUN_007dab30`/`FUN_007dad40`) or direct search
  `FUN_007daee0`. Margin sources, closed: literal 0; slot-42 action float
  (`FUN_004b00f0`: action-descriptor `+0x24`, or slot-75/1.0 for code
  0x68; family-B slot 42 always −1/0); group-minimum slot-75 stored at
  group `+0x11c` by `FUN_007d9380`; stored group `+0x360` reused on mover
  repaths (+2.0 quirk on store when target present). DE (rung 1), decomp
  (rung 3) and openaok (rung 4) each searched — nothing equivalent found.
- **Q3 (field name): `MaxRange`, inferred-strong.** HD loader
  `FUN_00892120` (Combat block of the unit type) + genieutils Combat order,
  anchored by BaseArmor's version-gated byte, BreakOffCombat byte position,
  and the GraphicDisplacement triple used as XYZ in `FUN_005a7b80`;
  behavioural gates (`>1.0` ranged gate, `+0x158` splash gate) cohere. No
  defining name string exists in HD or DE binaries (all `&name` strings
  enumerated: only `&search_radius`/`&work_rate`); decomp has no named field
  at 340. Ranked alternatives and the duplicate loader read are recorded
  above. Behaviour to replicate regardless of name: slot-75 = this float;
  0 for melee dat values, weapon range for ranged.
- **Q4 (units): answered by dat Type (rung 2 factory, direct).** Family A
  (slot 75 → `type+0x154`): types 50/60/70/80, vtables
  `0x9c44bc/0x9e7f40/0x9eb5d0/0x9eb090` (exhaustive scan: exactly four).
  Family B `0x9e82c0`: type 30 only. Type 40 is intermediate (slot 75 = 0,
  slot 42 = A implementation); types 10/20/25 return 0 via stubs. B is an
  ancestor class of A. C++ class names: unknown in every rung — not guessed.
