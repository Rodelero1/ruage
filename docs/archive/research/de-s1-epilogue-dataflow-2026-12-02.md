# S1 static dataflow: epilogue args + entry/frontier (dump carve, 2026-12-02)

Read-only pass over the re-carved dump `.text` (carve rebuilt 2026-12-02:
`AoE2DE_s.text.bin`, 0x3195000 B, 5,510 Memory64List runs, zero gaps —
same coverage as the 2026-11-27 carve, which this supersedes for citations).
Objdump below is against the carve rebased at file VA `0x140001000`.
Nothing copied into the repo, nothing written to `/app/AoE2DE/`;
scratch (`/tmp/dedump/`, `/tmp/carve_text.py`, `/tmp/dedump/s1-*.txt`) holds
the only game-derived bytes and is not committed.

## 1. `0x141077870` — post-search candidate validator, bool in `al`

Seven args (Win64 + three stack slots). Prologue spills name them:
`rcx`→`rbx`, `rdx`→`rdi`, `r8d`→`r15d`, `r9d`→`r14d`,
`[rsp+0x28]`-at-entry (`rbp`) = arg5, `[rsp+0x30]`-at-entry (`r12d`) = arg6,
`[rsp+0x38]`-at-entry = arg7 (compared against −1 at `0x1410779dd`;
−1 skips the clamp/128-fill region).

| Arg | Reg/slot | Role (from body use) |
|---|---|---|
| 1 | `rcx` | search ctx: tile cells `+0x119428/0x11942a` (0x1e0 stride), mask byte `+0x2db430`, count `+0x2db434`, array `+0x2db438`, allocator ctx `+0x18`, clamp bounds `+0x8/+0xc` |
| 2 | `rdx` | obstacle/unit object: `[rdi+0x180]` decrypted via the add-idiom (`0x65141ee66b383496`/`0x4bf9501e7914af14`) |
| 3 | `r8d` | coord A (cell-x compare at `0x141077997`, clamped at `0x1410779eb`) |
| 4 | `r9d` | coord B (cell-y compare, same sites) |
| 5 | stack (`rbp`) | commit owner: array `+0x438/+0x440`, result slot `+0x8` (written from `call 0x141602960`) |
| 6 | stack (`r12d`) | int, feeds the `0x141602180` fill loops as `edx` |
| 7 | stack | int, −1 sentinel disables the clamp/128-fill region |

Body shape: tile-cell fetch (`imul 0x1e0`, `and 0xf8` vs `[rbx+0x2db430]`);
coord-equality fast path (`edi==r15d && eax==r14d` → direct
`call 0x14106ec90` at `0x141077bb5`); `r8b==r13b` skips the inner call;
clamp loops against `[rbx+0x8]/[rbx+0xc]`; 128-count gate
(`[rbx+0x2db434]` vs 0x80) with nested `call 0x141602180` fills;
8-way neighbor-step jump table on `r13b` (via `[0x140000000+rax*4]`);
return 1 on `0x14106ec90`-nonzero, 0 on the `je 0x141077bdc` arm.

Contract at all three call sites: `al==0` → caller commits the owner array
(`[owner+0x440]=[owner+0x438]`), calls `0x141036f50`
(`rcx=[ctx+0x10]`, `rdx`=frame ptr, `r8`=frame int), driver returns 0;
`al!=0` → caller writes a float to the out-param (tile-cell `0x38420`
value or frame int via `cvtdq2ps`), same call, driver returns 1.
So 0 = candidate accepted, nonzero = candidate redirected.

## 2. The three call sites (driver `0x141078d60`, frame 0x548)

All pass `rcx=rsi` (same search ctx). What differs:

- Site 1 (`0x14107a06c`): `rdx=[rbp−0x78]` (decrypted unit from the
  `0x140d6c9e0/0x141616cf0` chain), `r8/r9=[rsp+0x54]/[rsp+0x50]`,
  arg5 `rbx=−0x28(rbp)` owner, arg6/arg7 = frame ints
  (`[rsp+0x5c]`-slot, `[rbp+0x4e0]`).
- Site 2 (`0x14107a118`): `rdx=r12`, `r8/r9=r15d`-family loop coords,
  arg5 `rdi` owner; reached from the main-loop bounds gate
  (`0x141079661/669 → 0x14107a0e8`), i.e. the in-loop candidate attempt.
- Site 3 (`0x14107a224`): `rdx=r13`, `r8d=edi`, `r9d=r15d`, arg5 `rbx`;
  post-loop phase. Its zero-arm falls through to the float-store +
  return-1 epilogue shared with site 2's nonzero arm.

Driver shape around them: candidate-collect loop over `[r13+0x1b0]`
objects with a two-vcall filter (`*0x2c0`, then `*0x610`, both must
return 1; `0x14107939e–3d5`); search budget math at `0x141079522–541`
(`ebx=cvttss2si(cost)`, `ecx=ebx×[0x14435d6a0]`, shifts) — **the
7500/10000 dword at `0x14435d6a0` is consumed here as the cost-budget
multiplier** (flag writer still UNREAD, consumer now CLOSED);
open-list cells `[rsi+0x119420/0x119424]` (8 B stride) with best-cost
tracking at `[rbp−0x68]`; loop bound = computed `−0x6c(rbp)` value
(×25, or ×19 on the `0x141728be0==1` arm) capped at 20000 (0x4e20);
mask-byte gate (`[rsi+0x2db430]` ≥ 0xf0 zeroes + `call 0x142d70587`,
else `+=8`); per-node sqrt `0x140a841c0`, accept flag via
`comiss` vs epsilon `≈1e-7` (`[0x1431fd5a0]`) at `0x14107960b/613/635`.

## 3. Entry `0x141059760` (MapAnalysis walk setup)

`(rcx, rdx, r8)` + internal `r9d` phase 1→2→3. `rcx` null-checked, then
`[rcx+0x10]` carried through the decrypt-add idiom into the
`+0x78` margin load (`movss [rax+0x78] @0x1410598be` → setter, unscaled).
`rdx` (`rsi`) feeds tile-count `0x141072970` and accessor `0x141076260`.
`r8` (`rbx`) is the unit: `+0x8` id stored to globals, `+0xf==0x50` +
`+0x868/+0x870/+0x878/+0x880/+0x888` chain selects phase 2/3.
`r9d`'s consumer beyond the global stores is UNREAD (no setter/call
takes it in the readable stretch) — Win11 ask 1.

## 4. Frontier `0x141078690` (PathingSystem.cpp validator)

Big frame, returns `al` ∈ {0, 1, 5} (`0x141078d10` returns 5 = bail).
Int args: `r12d=[rbp+0x1c0]` (−1 skips the object lookup),
`r13d=[rbp+0x1d0]` (count, ≤0 skips the add loop), plus frame
`0x1d8/0x1e8`. Float args in `xmm2/xmm3` (moved to `xmm8/xmm9`):
one coord must be ≥ 0.5 (`[0x1431b1420]`, `0x141078879–885`), else
fail-path. Tile conversion multiplies by **4194304.0 (2²²)**
(`[0x14329ce70]`, `0x141078891+`) then `cvttss2si`: exact fixed-point
quantize, compared equal across axes → `bl` ("start≈goal" flag),
which gates the duplicate-add skip (`0x141078abb–ae6`) and the margin
loads. Bounds built from decrypted `+0x78/+0x7c` floats with a
**−0.01 inset** (`[0x1432063d4]`, `0x1410790d1/0x14107914d`) —
the HD `−0.01` twin, now in DE too. `1.0` gate (`[0x14369ff64]`)
at `0x141079165`: `xmm8=[rbp+0x4c0]` ≤ 1.0 skips the squared-distance
check (`0x141079176–18c`). `*0x220(rax)` at `0x1410791c6` with
`ucomiss`-0.0: NaN/≠0 → mask-row arm (`+0xa6` fetch, `0x14111f580`,
`xor 0xff`, `bts 0xe`, `mov [rsi+0x2db434],0`); ==0 → second
decrypt chase + `[rax+0x18]` load. PathingSystem.cpp asserts (file
`0x14329cec0`) at `0x141078af4` (line 289), `0x141078c51` (313),
`0x141079264` (1073), `0x1410792c0` (1077); `0x14107a49e` (827) sits
in the driver.

## 5. What only a game state can resolve (Win11 asks)

1. Entry `r9d` phase consumer (which callee reads phase 2 vs 3).
2. Epilogue arg6/arg7 identities at each site (loop-carried iteration
   ints vs per-state values) — needs register capture at the three
   call sites in one walk.
3. `+0x78/+0x7c` field identities (unchanged: mover-radius inference).
4. `*0x220` slot-68 return semantics (speed vs isMoving) — live values.
5. Mask bit 0/1/2 meanings + row-base X + `0x141075e10` contract.
6. 7500/10000 mode-flag writer (`0x14434f292`).
7. Whether site-2 (in-loop) or site-1/3 (post-loop) fires on the four
   W1 fixtures — a trace or even save-game unit positions answer it.

## 6. What this closes for U32

Static attribution is done: every epilogue arg has a named role, the
commit/redirect contract is closed, the driver's three phases are
mapped, entry margin is confirmed unscaled in situ, and the frontier's
constants (0.5 / 2²² / −0.01 / 1.0 / 1e-7 / 4.0 / 7.5) plus the 7500
budget consumer are read from the exe. No behavior is ported by this
note. The port slice still needs W1's black-box answers (ask 7) before
any production change.
