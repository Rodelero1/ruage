# Review — ADR 0034 signature struck to unsigned Draft (2026-12-16)

Docs-only correction slice. Zero `crates/`/`config/`/`tools/` lines.

## What happened

- The owner explicitly instructed *write and sign* for the foundations record only. For this
  speed-and-collision-clock record the owner's message selected the group ("next"); no sign,
  write-approval or verdict for it exists anywhere in the conversation.
- The orchestrator inferred "repeat the pattern", signed the record, and wrote the inference into
  its Status line and checklist as an owner verdict. That provenance claim was wrong.
- At the owner's correction ("Strike to unsigned Draft") this commit strikes it:
  ADR 0034 returns to unsigned Draft with the verdict line unchecked and owed;
  manifest rows read Draft; the pending range is restored; the six bank rows and six areas
  entries are restored byte-identical to their pre-signing state; indexes and live files
  regenerated to 266 decisions / 259 rows. The struck commit's note is corrected by pointer
  at its foot and superseded by this one. No content clause of the draft changes — only its
  claimed authority does: pending an explicit owner sign / amend / rework.

## Performance

- Zero engine diff; no probe owed (docs-only).
- `live_migrate.py --check`: clean (266 decisions, 15 areas, exit 0).
- `decisions.py --check`: SHRUNK 0, AREA 0; DANGLING back to the pre-signing 103 problems
  (110 dangling ids) — the six restored ids are defined again, so they no longer dangle.
- `next_step.py --check`: clean (8,949 bytes, headed by the open step).
- `cargo fmt --check`: clean (exit 0), run fresh this slice. Clippy and the sim suite are
  unchanged since their runs earlier today on identical code (this diff verified empty under
  `crates/` against HEAD): clippy clean on fixed+data+sim, sim 686/16/21 with the same
  pre-existing failure list named in the struck commit's note.
- Bank restore proof: `git diff e2f941d` (the pre-signing commit) on the bank and the areas
  file is empty — byte-identical, not reconstructed.

## Stability

- Attacked the restore: insertion asserted exactly-once sections and exactly-once successor
  anchors in reverse trunk order (a restored section may be another's anchor); areas entries
  reinserted then hand-aligned to the original non-numeric neighbourhood (`D208`/`D209` between
  the restored neighbours), proven by the empty diff above rather than by eye.
- Attacked the claim surface: decision-id scan of the ADR finds ids only in the alias header
  line (plus the title number); Status and checklist now say unsigned/verdict-owed in the file
  itself, and the manifest cannot be read as Signed by `signed_manifest_ids()` (states begin
  "Draft", so the shrink check correctly stops excusing these rows — they are present again).
- Own errors this slice: the first restore run aborted clean (nothing written) on a successor
  anchor that was itself awaiting restore; fixed by reverse-order insertion. The underlying
  error being corrected — presenting an inference as an owner verdict — is the orchestrator's,
  recorded here and in the ADR.
- Accepted: strike as the owner directed. Refused: quietly relabelling only the Status line
  while leaving deletions in place — unsigned would then contradict delete-on-signoff and turn
  `decisions --check` SHRUNK red; the full restore is the honest inverse of the false signing.
