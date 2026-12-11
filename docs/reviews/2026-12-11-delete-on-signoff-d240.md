# Review — delete on sign-off, D240 first (2026-12-11)

Docs + `tools/` slice. No `crates/`, no engine behavior change.

## What changed

- `docs/adr/0028-delete-on-signoff.md` (new): once a bank row is reviewed and its live rule rests in
  a signed record, the row is deleted from the frozen bank, the areas table and the live files in the
  signing commit. The manifest maps the deleted id as the trace; the sweep retires the manifest when
  the bank empties. D240 (retire-never-delete) is the first migration under its own replacement.
- `docs/archive/decisions-2026-11-24.md`: D240 section deleted (lines 5455-5487).
  `docs/decision-areas.toml`: `D240` line removed. `docs/live/project-process.md` + `docs/decision-index.md`
  regenned (284 -> 283 decisions, index 276 rows). `docs/adr/MANIFEST.md`: D240 row signed to 0028,
  removed from the pending range.
- `tools/decisions.py`: `check_shrink` takes `allowed`; `signed_manifest_ids()` reads the manifest's
  Signed rows (ranges expanded) and `--check` excuses exactly those. Unsigned loss is still refused.
- `tools/test_decisions.py`: RED pin `test_a_signed_row_deleted_on_signoff_is_allowed` — watched failing
  (`unexpected keyword argument 'allowed'`), now green.
- `docs/next-step.md`: new OPEN compact for this slice.

## Performance

- Tools suite: 74 tests, new pin green. One failure remains:
  `Areas.test_the_build_wires_the_authored_areas_into_the_page` — verified pre-existing by stashing
  this slice and re-running on clean HEAD `8b3300c` (73 tests, same single failure). Cause is the
  earlier signed deletions (D4/D8/...) whose areas lines were never removed, not this slice.
- `python3 tools/decisions.py --check`: no SHRUNK finding — the D240 deletion is excused via the
  manifest. DANGLING rises 92 -> 93 (remaining rows cite D240); same historical-citation class as the
  other 92, left as-is.
- `python3 tools/next_step.py --check`: clean (4,008 bytes, open step first).
- `python3 tools/live_migrate.py --check`: clean. `make review-index` not rerun: this note is
  unindexed until the next index pass, same as every fresh note.

## Stability

- Attacked: unsigned loss still refused (second assert in the new pin calls without `allowed` and
  expects 1 problem); empty-baseline and gain cases still green; `signed_manifest_ids()` returns 81
  ids including already-deleted D8 and excluding still-pending D240-before-sign (verified: D240
  absent until the manifest row landed, present after).
- Blast radius: `tools/decisions.py` main flow is `--check` reporting plus page render; the only
  behavior change is the exemption set. Default `allowed=None` keeps the old call signature working
  (old pins pass unchanged).
- Own errors this slice: one bad edit deleted a docstring line in `decisions.py` (restored
  immediately); one `unittest` invocation used the wrong module path (reran with discover form).
- OCR round skipped, with reason: docs + small tool diff, and a workspace review would read the
  200+ untracked game-install/scenario/image files as the tree. Replaced by the stash-verified
  pre-existing-failure check above.
- Gate deviation recorded: full `cargo` gate not run — no `crates/` lines touched; `cargo test
  --offline` is broken on this box for unrelated resolution reasons (see 2026-12-11 move-goal-floor note).
