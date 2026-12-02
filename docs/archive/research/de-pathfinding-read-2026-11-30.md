# DE pathfinding read corpus — address table for the code slices

*2026-11-30. Read-only pass over the DE exe + live dump; nothing copied into the
repo, nothing written into `/app/ruage/`. Every later DE-pathfinding task cites
this file, not the binary. Where HD disagrees, both are recorded — the owner
picks per row later. Where an address is unreadable on this box it is marked
UNREAD with the exact next read, never a guess.*

Binaries: `/app/ruage/AoE2DE/AoE2DE_s.exe` (64-bit, image base `0x140000000`,
`.text` fileoff = VA − `0x140001000` + `0x400`), live dump
`/app/ruage/AoE2DE/AoE2DE_s.DMP` (module base `0x7ff726a70000`, `.text` carved
from Memory64List: full `0x3195000`-byte coverage, zero gaps; scratch only in
`/tmp/dedump/`). HD contrast: `/app/ruage/Age2HD/AoK HD.exe` (32-bit, base
`0x400000`, `.text` fileoff = VA − `0x400c00`). Disassembly below is against the
dump carve rebased at file VA `0x140001000` unless marked `exe:`.

## 1. `+0x78` margin base — chain closed, field identity UNREAD

The HD analog (`movss [reg+0x34]` × multiplier) exists as
`movss xmm,[reg+0x78]` at four confirmed sites:

| site | load | multiplier | setter call |
|---|---|---|---|
| ActionGather `0x140b7b441` (exe-readable) | `movss xmm2,[rax+0x78]` | ×0.95 `[0x14369ff60]` (`0x3F733333`, neighbour `0x14369ff64` = 1.0) `@0x140b7b446` | `0x141121350` `@0x140b7b44e`, `dl`=1 (`mov $0x1,%dl @0x140b7b401`) |
| MapAnalysis walk `0x1410598be` | `movss xmm2,[rax+0x78]` | none (unscaled) | `0x141121350` `@0x1410598c3` (`dl`=1 set `@0x14105989b`); 2nd call `@0x141059bbf` |
| MovingObject region `0x141218e88` | `movss xmm2,[rax+0x78]` | none (unscaled) | `0x141121350` `@0x141218e8d` |
| mover-side `0x14120ce47` region | margin path via setter `@0x14120ce70`-area; `+0x84` fed by `[rax+0x220]` (see §3) | — | — |

Setter `0x141121350`: `movss [rcx+0x58],xmm2; mov [rcx+0x57],dl; ret`
(`rcx` = ctx singleton `[0x144357fe0]` at the ActionGather/walk sites).
ActionGather then box-tests (`0x14111c660 @0x140b7b4cc`) and resets via the
same setter with `edx`=0, margin 0.0 (`@0x140b7b4d8–0x140b7b4dd`).

Pointer chain at ActionGather (closed to this precision): `rsi` = first arg
(`mov rsi,rcx @0x140b7b336`); `rax = [rsi+0x10]` (`@0x140b7b3fd`, also
`[rcx+0x10] @0x140b7b376`); `add rax,rbp` with `rbp` =
`0x65141ee66b383496` (`@0x140b7b418`); `add rax,r14` with `r14` =
`0x4bf9501e7914af14` (`@0x140b7b42d`); then `[rax+0x78]`. Same decrypt-add
idiom as the string-literal decrypts, applied to a pointer here.
`+0xa6` (passability row: `movzx edx,word [obj+0xa6] @0x140b7b3c6` →
`call 0x14111f580`) is read in the same function off the same style of
decrypted pointer — consistent with one decrypted unit struct, not proven.

**UNREAD:** which struct field `+0x78` is (mover radius vs another
radius/attribute). Next read: RTTI/vtable identification of the decrypted
pointer, or a live watchpoint (`ba r4`) on the `+0x78` dword with a mover
selected — static work ends here.

## 2. `+0x84` multiplicand — caller-passed float, values per site

Entry prologue of the box test `0x14111c660`: `movss xmm0,[rsp+0x128]`
(`@0x14111c67a`) → `movss [rcx+0x84],xmm0` (`@0x14111c6a2`). The `+0x84`
field is a per-call float argument (caller `[rsp+0x58]` for ActionGather-frame
layouts), not a struct constant.

Recompute `@0x14111cd27–0x14111cd34`: `movss xmm0,[rbx+0x84]` /
`mulss [rbx+0x58],xmm0` / `movss [rbx+0x58],xmm0` (`rbx` = ctx: same
`+0x57`/`+0x58` layout as the setter writes). Two gates in front of it:
(a) obstacle-shape probe `0x14111ccb2–0x14111cd39`, active only when ctx
`+0x56` nonzero — walks `[rdi+8]` → `+0x18` → `call 0x1416026d0`
(`@0x14111cced`), then `call 0x141732cd0` (`@0x14111cd0d`);
(b) virtual `call *0x610(rax)` on the `[rdi+8]` object (`@0x14111cd1d`),
`test eax,eax @0x14111cd23`, `je` skips the recompute.

18 callers of `0x14111c660` (E8 scan of the carve): `0x140b7b4cc`,
`0x140cf35ae`, `0x1410618b0`, `0x141062e55`, `0x141067cdb`, `0x141067eeb`,
`0x141067f75`, `0x1410d26c0`, `0x1411083c9`, `0x1411095c8`, `0x14120ce47`,
`0x14120d792`, `0x14120f04f`, `0x141211770`, `0x1412178e5`, `0x141218f0b`,
`0x141219152`, `0x14128823a`. Sampled `+0x84` sources: literal 1.0 from
`[0x14369ff64]` at ActionGather (`0x140b7b479–0x140b7b490`),
`0x141061862`, `0x140cf34df`, `0x1412190ff`; per-obstacle float
`movss xmm0,[rax+0x220] @0x14120ce00` at the mover-side `0x14120ce47` site
(feeds Step 3's predicate value straight into the margin).

**UNREAD:** the `+0x84` source at the 8 call sites with no `[rsp+0x58]`
store in the preceding 220 B (`0x141067cdb`, `0x141067eeb`, `0x141067f75`,
`0x1410d26c0`, `0x1411083c9`, `0x1411095c8`, `0x141211770`, `0x14128823a`) —
their frames put the stack arg in a different slot. Next read: per-frame
`movss [rsp+XX]` hunt at each of the 8 sites (same pattern, wider window).

## 3. `*0x220` per-obstacle predicate — velocity-shaped, identity OPEN

Three attributed sites (full E8 scan: ~80 `call *0x220` in the carve —
vtable slot `0x220`/8 = 68 is called all over; only these three sit in
pathing/movement code):

- PathingSystem `0x1410791c6`: `mov rax,[r13]` / `mov rcx,r13` /
  `call *0x220(rax)`; `ucomiss xmm1(0.0),xmm0 @0x1410791cf`;
  `jp`/`jne → 0x141079260` (mask-row/bit arm: decrypt chase, `movzwl
  0xa6(rdx)`, `call 0x14111f580`, `xor $0xff,eax`, `bts $0xe,eax`,
  `mov [rsi+0x2db434],0`); `== 0.0` falls through to a second decrypt chase
  + `[rax+0x18]` load. Reached only if `xmm8 > 1.0`
  (`comiss [0x14369ff64],xmm8 @0x141079165`) after the integer
  squared-distance key (`sub @0x141079176/17a`, `imul @0x14107917d/180`,
  `add @0x141079183`, `movd/cvtdq2ps @0x141079185-189`, `comiss xmm0,xmm6
  @0x14107918c`).
- MovingObject `0x14120f59f`: `call *0x220(rax)`; `comiss xmm0,xmm6
  @0x14120f5a5`; `ja` takes the early-return path — return value raced
  against a live register, not a constant.
- Box-gap `0x14106166a`: vfunc float must equal `xmm14`
  (`ucomiss xmm14,xmm0 @0x141061670`, `jp`/`jne → 0x141061686` sqrt path via
  `call 0x140a841c0`); on equality, `comiss [4.0 @0x1431fd878],xmm8
  @0x141061678`, `ja → 0x141061728` (rejoin loop). A 4.0 (= 2.0²) gate on the
  squared gap, behind a float-equality gate on the vfunc return.

Vocabulary anchor: `isMoving=%d` lives in the exe (format string
`Radius=(%5.2f, %5.2f), lastMoveTime=%d, isMoving=%d`, exe fileoff
`0x32b0f6a`); the two live refs are decrypted-region only, as previously
recorded.

Verdict: float-returning virtual, compared numerically everywhere (vs 0.0
with NaN→skip at PathingSystem; vs live registers elsewhere; 4.0/dist² gate
at box-gap; its value doubles as the margin multiplicand at `0x14120ce47`).
Speed reading strengthened; isMoving-vs-speed identity still **OPEN** —
a slot-68 getter returning speed and a boolean isMoving would both fit the
call shapes. Next read: RTTI name of the slot-`0x220` vtable entry on the
obstacle type, or live values (moving vs stationary obstacle).

`*0x2b8` stays eliminated (factory), as previously recorded.

## 4. Mask rows, 7500 writer, frontier key, start-inside

- Bitmask setter `0x141075b80` (mechanism CLOSED): bit-index arg in `edx`;
  mask `1 << (idx & 31)`, dword `(idx + (idx & 31)) >> 5 + 15`; `r8b == 1`
  sets (`or`), else clears (`and ~`); then walks the `+0x8` row chain while
  the kind arg (`r11d`) == 2, setting/clearing bit 2 (mask 4) at `+0x3c`.
  31 callers confirmed by E8 scan (`0x140b93893`, `0x140b938a8`,
  `0x14107153f`, `0x141071702`, `0x141114cca`, `0x141114cdb`, `0x141114da0`,
  `0x141115ff3`, `0x1411160a8`, `0x1411160cb`, `0x1411160dc`, `0x141116454`,
  `0x1411165f9`, `0x14121114f`, `0x141211442`, `0x141211453`, `0x141211aeb`,
  `0x141211e3b`, `0x141211fce`, `0x141212921`, `0x14121319b`, `0x1412143e2`,
  `0x14121460d`, `0x14121461e`, `0x14121465d`, `0x14121466f`, `0x141214d6c`,
  `0x141214d7d`, `0x141214d92`, `0x1412153ec`, `0x1412153fd`). Sample:
  ActionGather sets bit 1 (`edx=1 @0x140b93887`, `call @0x140b93893`) and
  clears bit 0 (`call @0x140b938a8`) on row base `[X+0x3f0]` around a
  `call 0x141075e10`. **UNREAD:** what bits 0/1/2 mean. Next read:
  identify X (`rdi+0x10` chain) and `0x141075e10`'s contract. (Tile
  occupancy itself is the separate qword bitmask: `test [rcx+rdx*8],rax
  @0x140b7b3f3`, tile linear index, `jnz → blocked @0x140b7b57d`.)
- 7500 writer CLOSED: `0x14019a530`: `cmpb $0,[0x14434f292]`;
  `eax = 7500` (`mov $0x1d4c @0x14019a537`), `ecx = 10000`
  (`mov $0x2710 @0x14019a53c`), `cmovne` (`@0x14019a541`);
  `mov [0x14435d6a0],eax @0x14019a544`; `ret`. The dword is BSS in the exe
  (VA in vsize-only range, no file bytes); the live dump holds 7500, i.e.
  the flag was 0 at dump time. Zero LEA-rip and zero absolute refs to
  `0x14435d6a0` anywhere in `.text` — this function is the only writer.
  **UNREAD:** what sets the `0x14434f292` flag (7500 vs 10000 mode). Next
  read: xrefs to `0x14434f292` (none in `.text`; likely another section or
  module).
- Frontier key CLOSED (bounded): integer squared tile-delta
  (`0x141079176–0x14107918f`, see §3) — sub/imul/add, `movd`/`cvtdq2ps`,
  `comiss` vs the live bound. No `+16` add and no table fetch in the
  decision stretch. (Bound: this is the key *comparison*; the neighbour
  enumeration feeding it was not re-mapped in this pass.)
- Start-inside CONFIRMED ABSENT (bounded): MapAnalysis walk entry
  `0x141059760` (null check, tile count `call 0x141072970 @0x141059793`,
  `cmp $0x2 / jle` bail) pushes the start unconditionally; the blocked test
  `0x14111d0c0` is called only `@0x1410599ce` inside the walk, the segment
  test `0x14111d8e0` only `@0x141059990`. Full caller lists recorded:
  `0x14111d0c0` ← `0x140b93849`, `0x1410599ce`, `0x141062696`,
  `0x14106272f`, `0x141067238`, `0x141069100`;
  `0x14111d8e0` ← `0x140b9374c`, `0x141059990`, `0x141062653`,
  `0x1410626e6`, `0x141062dea`, `0x1410671fa`, `0x141067c77`,
  `0x141067e98`, `0x141067f1f`, `0x1410690b7`, `0x1410d2593`,
  `0x141108312`, `0x14120cda0`, `0x14121788c`;
  `0x1410729e0` (tile accessor, not a predicate) ← `0x141050e96`,
  `0x141059a97`, `0x141062e80`, `0x141211645`, `0x1412117b3`.
  The `0x141062xxx`/`0x141067xxx`/`0x141069xxx` entries were not audited for
  start-tests — the absence claim covers the walk + ActionGather entries.

## 5. Post-search candidate, range bound, touching, melee arm

- `0x141077870` LOCATED (was the one unread post-search candidate): real
  bool-returning function over the tile array (`[rbp+0x438]`/`[rbp+0x440]`
  bounds shape, same as the walk), early-out `je @0x1410778af`. Three call
  sites, all in the PathingSystem epilogue region: `0x14107a06c`,
  `0x14107a118`, `0x14107a224` (sample: `call @0x14107a06c`;
  `test al,al @0x14107a071`; `jne`-on-nonzero skips the array commit +
  `call 0x141036f50`). **OPEN:** full arg/dataflow — next read: attribute
  `rdx`/`r8d`/`r9d`/stack args at the three sites.
- Range bound, address CLOSED / identity UNREAD: `movss xmm12,[rbp+0x9b8]
  @0x1410612b8`; `comiss xmm1,xmm12; setae al @0x1410612c1`; `al != 1 →
  return 0` (`@0x1410612cc → jmp 0x141062b97`); i.e. the step is skipped
  unless bound ≥ `xmm1`. Pre-gates are two `ucomiss` equalities
  (`[r14+0x100]` vs `xmm0 @0x14106128e`, `[r14+0xfc]` vs `[r14+0x104]
  @0x1410612a3/2ac` — both-equal also returns 0). `[rbp+0x9b8]` is a stack
  spill, and neither it nor `xmm1` was traced to a named value. Next read:
  backward slice from `0x1410612b8` for the spill store and the `xmm1`
  (gap?) origin across the `0x141061503–0x141061728` loop.
- Touching polarity SPLIT, mechanism identified: HD collides on touch —
  re-verified from `/app/ruage/Age2HD/`: four `comiss` + `jnbe` to
  `0x840a24` (`@0x840959/62/77/80`; `0x840a24` is loop-continue, fall-through
  is the obstructed arm), i.e. `<=` on all four axes. DE's per-sample float
  gates are map-bounds only (`comiss` + `ja → al=1 blocked @0x14111d50a`;
  fall-through `al=0 @0x14111d506`; gates `@0x14111d1e5/220/236/24c`):
  object overlap goes float→tile-index (`cvttss2si @0x14111d208–0x14111d216`)
  then a per-tile bitmask walk (`shr 3`/xor/table `0x1bc`/`0x2c4`
  `@0x14111d29d–0x14111d2ee`). **UNREAD:** exact touching-tile inclusion
  (truncate puts an on-boundary max edge *into* the next tile, but range-end
  inclusivity was not closed). Next read: live fixture with a grown-box edge
  exactly on a tile boundary, or index-range trace at `0x14111d255–0x14111d2ee`.
- Melee-arm box usage UNREAD: no separate melee-reach box routine isolated;
  the movement-region `0x14111c660` callers (`0x141211770`, `0x1412178e5`,
  `0x141218f0b`, `0x141219152`) use the same margin plumbing (`+0x78`
  base, `+0x84` = 1.0). Next read: live backtrace attributing the
  `0x14121xxxx` callers to melee vs move.

## 6. Target-done / exact-waypoint — confirmed absent in DE

Zero narrow hits in exe **and** in the full 9.3 GB dump for
`That collision`, `Setting position to exact waypoint.`,
`faking`, `AddFuture`, `mConsecutive`, `boundaries of where this unit`
(`grep -c` = 0 in both). (Wide-char sweep done on the exe only — no wide
`isMoving`; the one narrow `isMoving` hit is the format string above.)
No target-arm string, no exact-waypoint string, no id-array ignore list, no
`AddFuture*` parent-path idiom: all four HD mechanisms have no DE string or
code counterpart found. Recorded as confirmed absence (bounded by the
narrow+exe-wide sweep), not as proof of no function.

## Still open (with next reads)

1. `+0x78` field identity — RTTI/live watchpoint (§1).
2. `+0x84` at 8 call sites — per-frame stack-slot hunt (§2).
3. `*0x220` speed-vs-isMoving — slot-68 RTTI name or live values (§3).
4. Mask bit 0/1/2 meanings — caller X + `0x141075e10` contract (§4).
5. 7500/10000 flag `0x14434f292` writer — xrefs outside `.text` (§4).
6. Range bound `[rbp+0x9b8]` + `xmm1` — backward slice (§5).
7. Touching-tile inclusion — live boundary fixture (§5).
8. Melee-arm attribution — live backtrace (§5).
9. `0x141077870` arg dataflow — three call-site slices (§5).

## Method note

Static `rabin2`/`rizin`/raw-byte reads plus one `objdump` pass over a fresh
`.text` carve parsed from the dump's Memory64List (5,510 runs, module base
`0x7ff726a70000`, zero gaps). No debugger, no live process: every UNREAD
above names a dynamic read because the static well is dry there, not because
it wasn't tried. Scratch (`/tmp/dedump/`, `/tmp/t1.py`, `/tmp/carve*.py`)
holds no game bytes that belong in the repo and was not committed.
