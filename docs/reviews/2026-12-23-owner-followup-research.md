# Review — owner follow-up research: driver, MaxRange, unit families (2026-12-23)

Docs-only slice: research record (`docs/archive/research/tier-cost-open-items-owner-followup.md`,
510 lines, written by the research subagent), summaries folded into
`tier-cost-open-items.md` + `prior-art.md`, ADR 0038 draft's driver/margin paragraphs
rewritten to the traced form, compact updated. Zero `crates/`/`config/`/`tools/` lines
(`git diff HEAD` on those paths verified empty at commit). Draft remains unsigned.

## What landed

- **Q2 driver answered (HD, direct):** order appliers `FUN_0080c650`/`FUN_0080d6d0` →
  group assembly (`FUN_007d9380`, `group.cpp`) → dispatcher `FUN_007da540` (slot-42
  `+0xa8` until one unit answers ≠ −1) → `FUN_007dad40` / `FUN_007dab30` /
  `FUN_007daee0` / margin-0 installer by action code. Margin sources closed: literal 0,
  slot-42 out-float (action-descriptor `+0x24`, or slot-75/1.0 for code `0x68`;
  family-B slot 42 always −1/0), group-min slot-75 at `+0x11c`, stored group `+0x360`
  reused on mover repaths (+2.0 on store with target — unexplained quirk named).
  Byte-scan: exactly 11 call sites to `FUN_007db2a0`, no tail jumps.
- **Q3 field name `MaxRange`, inferred-strong:** HD Combat loader `FUN_00892120`
  mapped via genieutils Combat order (main session spot-checked the vendored header:
  DefenseTerrainBonus → BonusDamageResistance → MaxRange → BlastWidth → ReloadTime →
  ProjectileUnitID → AccuracyPercent → BreakOffCombat → FrameDelay →
  GraphicDisplacement), anchored at the <11.52 BaseArmor byte gate, BreakOffCombat byte
  and the GraphicDisplacement triple used as XYZ. Behaviour stated for replication
  regardless of name: slot 75 returns this float; dat values villager/knight/militia 0.0,
  archer 4.0. No defining name string in HD/DE (85 `&name` strings enumerated);
  duplicate `+0x154` loader read flagged unexplained; alternatives ranked weak.
- **Q4 units closed by dat Type (HD factory, direct):** family A = types 50/60/70/80
  (exhaustive `.rdata` scan: exactly four vtables carry the A slot-75 impl); family B
  `0x9e82c0` = type 30 only; type 40 intermediate; 10/20/25 stub-0; types 40/50 zero
  x1-dat units (counts in the note: type 30: 2860, 60: 1824, 70: 4179, 80: 3404).

## Performance

- Zero engine diff; no probe possible or owed (binary research, no Rust touched).
- Measured research costs: `/tmp` tooling had been wiped by the nightly reboot and was
  rebuilt (Ghidra 12.2 + `rea-agents@7.2.0`); targeted decompiles only, no
  `decompile-all` (the `FUN_0077ef20` hang from 2026-12-22 avoided by construction).
- OCR (`ocr_review`, workspace, exclude `AoE2DE/**`): 0 findings, honest scope as
  before — selection covered only the untracked `.herdr-restore.json`; all changed
  docs excluded as `unsupported_ext`. OCR substantiates nothing about the text.

## Stability

- **Attacked the Q3 mapping:** it is inference across rungs (HD numeric layout →
  genieutils names), and is labelled inferred-strong everywhere it now stands — never
  "quoted". The anchors are load-bearing and double-ended (version-gated byte at the
  front, BreakOffCombat + XYZ triple at the back); the duplicate `+0x154` read is
  recorded as unexplained rather than smoothed over, and the schema-table decode
  (`DAT_009ae6b0`) is named as the remaining certainty rung.
- **Attacked the Q2 chain:** call-site closure rests on an exhaustive byte-scan of
  `.text` (`E8` rel32 calls, no `E9` tail jumps or `imm32` references to
  `FUN_007db2a0`), reproducible from the exe alone; the code-1 fall-through was verified
  at instruction level, not pseudocode prose. DE/decomp/openaok negatives are stated
  with what was searched (DE strings: margin hits UI-only; decomp: no dispatcher or
  margin setter; openaok: no window exists).
- **Attacked the Q4 lists:** the "returns 0" stub appears at 60 `.rdata` words, so
  family B is identified by the factory ctor chain, not by the stub; family A's list is
  closed by an exhaustive scan (exactly four vtables). C++ class names are recorded
  unknown in every rung — not guessed.
- **Refused:** naming the families from decomp slot positions (decomp slot 75 is
  `vfn_75`, unnamed — correspondence unknown); claiming the defining quote for MaxRange;
  explaining the +2.0 store quirk or code 10003 without a read.
- **Own errors:** none this slice. The main session independently spot-checked the one
  load-bearing cross-rung mapping (genieutils Combat field order) against the vendored
  header before integrating.
