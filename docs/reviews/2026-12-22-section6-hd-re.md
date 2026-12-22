# Review — HD margin traced by REA 7.2.0 (2026-12-22)

Docs-only slice (research record + draft correction). Zero `crates/`/`config/`/`tools/`
lines (`git diff HEAD` on those paths verified empty). Full evidence:
`docs/archive/research/tier-cost-open-items.md` (REA pass section) and the dated
`docs/prior-art.md` entry. Tools lived outside the repo in `/tmp/opencode`
(`rea-agents@7.2.0` via npx, Ghidra 12.2, corpus `/tmp/opencode/hd-pseudo/`);
the HD install was read-only throughout.

## What landed

- Margin (item B) traced end to end in HD pseudocode and the ADR 0038 draft's two
  margin paragraphs corrected to the traced form (order sources, slot-75
  implementations, class-`0x21` forcing, path `+0x20` plumbing). Substitution (A)
  corroborated in the mover. Held-place (C): HD resolver located
  (`FUN_008b5090`, `stat_obj.cpp`) and its 8 callers classified — none a gather loop.
- `docs/next-step.md` compact updated. Draft remains unsigned; no bank/manifest changes.

## Performance

- Zero engine diff; no probe possible or owed (binary research).
- Measured: first cold decompile 251 s (full import); with checkpoint dir, targeted
  decompiles 10–22 s. `decompile-all` wrote 10,851 functions, then hung ~3 h on
  `FUN_0077ef20` until a server restart cancelled it; that function is excluded and
  named. A `--resume` with an address range selected **0** functions (recorded REA
  behaviour this slice) — remaining ranges were covered by targeted calls instead.
- OCR (`ocr_review`, workspace, exclude `AoE2DE/**`): 0 findings, honest scope as
  before — selection covered only the untracked `.herdr-restore.json`; all changed
  docs excluded as `unsupported_ext`. OCR substantiates nothing about the text.
- No cargo run: no Rust touched; offline resolution still broken here.

## Stability

- Attacked the vtable attribution: the first slot-75 scan (pointer-run starts)
  returned allocators/atexit handlers — false starts inside pointer arrays. The
  claim rests only on the second pass: vptr-store immediates filtered to
  vtable-like starts, then **slot-pattern alignment cross-checked across five
  unit-family vtables** (identical slots 70–82 and 144–152, position getter at
  147/148 = `FUN_004b0a90` copying `+0x104`), with constructor stores confirming
  base/derived pairs (`FUN_005a7390` → `0x9c44bc`, derived → `0x9e7f40`).
- Attacked provenance: no PDB symbols load, so every name is `FUN_<address>`;
  family A/B class names, class `0x21`, class `0xd` and the dat field name at
  type `+0x154` are **not** identified and are recorded as unknown, not guessed.
  Ghidra pseudocode is treated as a reading aid: every margin claim was tied to
  instruction-level anchors (xrefs lists, slot dumps, the `0x3f800000` literal,
  `2 < in_ECX[0x52]`) rather than prose alone.
- Refused: naming the `+0x154` dat field from offset neighbours; claiming the
  path-margin origin beyond `FUN_007db2a0` param_4 (its callers untraced);
  settling the driver; re-running the full range after the resume-selected-0
  result (targeted decompiles covered every function the findings cite).
- Own errors this slice: the first vtable scan's false-start targets (above) —
  caught because the "implementations" were allocators, discarded before any
  record was written from them. One interim report to the owner overstated
  nothing material but preceded the caller classification; final numbers here
  supersede it (8 resolver call sites, 5 margin call sites + group-min).
