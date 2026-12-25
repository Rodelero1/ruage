# Review — jurrian/ageofrust evaluation and cooperation options (2026-12-25)

Docs-only slice: evaluation note (`docs/archive/research/ageofrust-evaluation-2026-12-25.md`),
prior-art entry 2026-12-25, compact in `docs/next-step.md`. Clone HEAD `9c2138c`
(2026-12-24) read-only at `/tmp/opencode/ageofrust-eval`; zero `crates/`/`config/`/
`tools/` lines changed (verified at commit time). No external contact made; the
cooperation pick is the owner's, recorded as owed in the compact.

## What landed

- **Identity resolved against the README:** the README front still says the game
  reads your DE copy (`README.md:18-22,87-88` at their HEAD); superseded in-repo
  by `docs/roadmap.md:3,7-9,13-19` and `CLAUDE.md:5-7` — AoK 1999 (`VER 5.7`,
  unencrypted exe) is the 1.0 reference, DE deferred to planned 2.0.0. Converter
  carries both readers (`aok/`, `dat/`). We target HD 5.7.
- **Scale/activity:** repo created 2026-12-17; 512 commits to 2026-12-24, all
  Jurrian Tromp (+Claude Sonnet co-author lines); ~74,638 LOC Rust, 199 files,
  9 crates; 0 PRs; 1 open issue (#2, units walking through each other).
- **Corroboration found:** their AoK combat reader names the float after
  `defense_terrain_bonus` as `Combat.max_range`
  (`crates/convert/src/aok/units.rs:132,163`) — second implementation naming
  the slot we inferred as `MaxRange` at HD `type+0x154`; recorded as
  corroboration, not proof (AoK layout lacks the adjacent DE
  `bonus_damage_resistance` float).
- **Options A–F** with costs and the GPL-3.0-or-later vs MIT OR Apache-2.0
  boundary (no code into `crates/`; ruage-tools separate-repo precedent);
  recommendation B (facts-only exchange) then C (joint RE) if accepted.

## Performance

- Zero engine diff; no probe possible or owed (external read-only evaluation, no
  Rust of ours touched). Measured cost of verifying their claims:
  `cargo test -p oar-core -p oar-sim` in the clone — **325 passed, 0 failed,
  4 ignored** (core 41; sim lib 268; golden 6; 1; save fixtures 9). Online run;
  `--offline` fails on uncached `ron` in this environment. The Bevy `oar-game`
  crate was read, not built — game-crate claims in the note are labelled read.
- OCR (`ocr_review`, workspace, exclude `AoE2DE/**`): 0 findings; honest scope
  as before — selection covered only the untracked `.herdr-restore.json`; all
  changed docs excluded as `unsupported_ext`. OCR substantiates nothing here.

## Stability

- **Attacked the DE/AoK resolution:** the owner's quoted README line is real
  text at their HEAD — verified by direct read, then checked against three
  independent in-repo sources (`roadmap.md`, `CLAUDE.md`, the 1.0.0 commit
  message and `docs/roadmap.md:35` release note) before calling the README
  stale. The converter's two readers (`aok/` + `dat/`) confirm both targets
  exist in code; the note states which is current per their own decision
  record, not per the README banner.
- **Attacked the quality claims:** test counts were measured by running their
  core+sim suites here, not taken from their README/TODO (their TODO says 787
  tests on 2026-12-20; count at HEAD is 875 `#[test]`s). CI claims are marked
  read-not-run. Single-author + AI co-authorship is recorded as a risk
  (bus factor, 8-day churn), not smoothed over.
- **Attacked the MaxRange corroboration:** kept at "corroborates the name
  candidate" — their schema names are inherited knowledge (openage/genie
  lineage), AoK layout differs beside the slot, and no defining string exists
  in HD/DE binaries. Not upgraded to proof.
- **Licence attack:** GPL-3.0 code crossing into MIT/Apache `crates/` would
  contaminate the whole work; the note's options keep code either out
  (facts-only A–D) or GPL-contained (E), with the ruage-tools precedent named.
  No code, snippets beyond field-name facts, or structure was copied.
- **Refused:** recommending merger/convergence (F) — different reference rung
  (AoK/DE vs our HD 5.7), different client, licence block; recommending any
  external contact without the owner's explicit pick; treating HD evidence as
  DE evidence for their 2.0.0 unknowns.
- **Own errors:** none this slice. The evaluation was interrupted mid-run by
  the owner's README quote; the DE-vs-AoK question it raised was re-verified
  against the clone before anything was written down.
