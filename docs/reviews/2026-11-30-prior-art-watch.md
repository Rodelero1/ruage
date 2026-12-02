# 2026-11-30 - prior-art watch: no project due, and the monthly sweep prints eight candidates

Documentation only: **27 lines added to `docs/prior-art.md`** and this note. No `crates/`, `config/`, `tools/`,
`build/` or `Age2HD/` file touched; no test, no fixture, no production code. The gate read all **15** watched heads at
09:00:07 and printed **no project line**. The monthly discovery sweep found **26** repositories not on the watchlist,
printed the newest **8**, and left **18** unseen for the next sweep.

**The tree moved under this note.** It was written on `3396964`; while the first suite run was finishing, `origin/main`
advanced to `f4226d8` - **43 commits, 113 files, +5,428/-8,648**, the geometric solver landing and the tile system
deleted (ADRs 0014-0022). The commit was rebased onto `f4226d8` and every number below was re-measured there. The
first, stale run is named in "My own errors" rather than deleted.

## Performance

- **The gate:** 15 API reads, one per watched repository. `build/prior-art-state.json` holds **15 entries**, every one
  with `last_checked_at: 2026-11-30T09:00:07+00:00` - the loop completed rather than dying early, and a repository
  whose head read failed would be absent from that file. File size **4,186 bytes**; no `DUE` line was printed.
- **The sweep:** 5 search queries x 30 results = at most 150 rows, filtered to 26 fresh candidates; **8** printed
  (`DISCOVERY_MAX_REPORTED`) and exactly 8 keys added to `build/prior-art-discovery.json`.
- **Suite at `f4226d8`:** `cargo test --offline` -> **218 `test result:` lines = 213 test binaries + 5 doc-test runs**,
  **946 passed, 0 failed, 23 ignored**, exit 0, **14 m 48 s wall / 22 m 13 s user** on the 2-CPU cgroup
  (`build/test-2026-11-30.log`, gitignored). Totals re-summed independently with `grep -o '[0-9]\+ passed' | awk`.
- **Clippy:** clean, exit 0, **15.9 s** (a rebuild after the geometry batch, not a warm no-op).
- **`cargo fmt --check`: green.** The red at `crates/sim/tests/gather.rs:527` that the last four watches reported is
  gone - `2b136b0` ("fmt: cargo fmt on take-gate deletion") fixed it in another session's commit, not this one, so no
  debt is claimed here.
- **`make ai-review`:** answered **"skipped - 0 files, 0 comments, 0 tokens, 0s"** (`build/ocr-review.json`), because
  the recipe's `OCR_EXCLUDE` is `docs/**,build/**,target/**,config/gamedata/**,**/*.html`. Re-run on the rebased base;
  no findings to accept or refuse.

## Stability

1. **"No watched project moved."** The gate's output contains no project line, and all 15 state entries carry this
   run's timestamp - so the check is "the loop ran and found nothing due", not "the check crashed before printing".
2. **"Eight is the whole printed set."** `build/prior-art-discovery.json` gained exactly the eight keys named in the
   report (`198agk`, `cberes`, `dreamaker12313`, `exteriorforeman`, `shellbear`, `thbrown`, `vitrie32`, `zetatwo`),
   each stamped 09:00:07. The other 18 were not marked seen, so they are queued, not lost - the code path saves only
   `fresh[:8]`.
3. **"OpenAok-HD is new work."** Attacked and refuted through the API's embedded `template_repository`: created
   2026-11-23 from `Dreamaker12313/OpenAok`, itself a fork of `Zaydme/openaok` (already watched), **60,055 KB**
   against upstream's **9,768 KB**, and the README describes an Android touch front end. A top-level `fork: false`
   alone would have missed it: the repository was made from a template copy, not a GitHub fork.
4. **"The recommended repository is readable."** `shellbear/aoe2-web`: created 2026-11-29, **4,805 KB**, C++ with
   `emscripten`/`webassembly` topics; its README says it reconstructs HD **5.8** and every function carries the address
   it has in the original. `NOTICE.md` says not for commercial use and there is no SPDX id, so the note records the
   watch flag and the never-copy flag together.
5. **"Wololoader is what it says."** MIT, **3,840 KB**, C; its README documents custom civs from **id 35 up**, custom
   resources, Lua and an in-game Mods screen for HD **5.8**. Judged second: it extends the original executable, not a
   from-scratch engine.
6. **"The rebase kept both writers' work."** `git pull --rebase` auto-merged `docs/prior-art.md` (their 2026-11-28
   survey at the bottom, this run's section at the top); `docs/reviews/INDEX.md` conflicted because it is generated
   and was regenerated with `make review-index` (**367 notes over 30 dates**) rather than hand-merged. The rebased
   commit is 3 files, +93/-2, and the 2026-11-30 heading appears once in a 2,365-line file.

**The failure no check covers:** every claim above about a candidate is its author's description or README, and nothing
here builds or runs either one. The sweep cannot tell a serious reconstruction from a weekend demo. The first real
evidence would be opening `src/` and matching one function address against our own Ghidra map - deliberately not done,
because candidates are the owner's to judge, not this run's to study.

**A number I misreported before:** the 2026-11-27 note called **228** "test binaries". It is **223 binaries plus 5
doc-test runs**; the count came from `test result:` lines, which include doc-tests. The pass/fail totals were right.

## My own errors this run

- The first metadata read piped `curl` through `head -c 1200` and stopped inside the owner block, so size, creation
  date and licence were missing; the fix was to write each response to a file. Then `grep` over the whole JSON merged
  the repository with its embedded template repository, which briefly read as a repository that was and was not a
  fork; matching `full_name` resolved it.
- The discovery header says 26 while only 8 lines follow. I first treated the invisible 18 as report material before
  re-reading the state code: the cap is deliberate, and the rest return next month.
- **The first suite measurement was taken on `3396964`, the tree this run started from, and origin advanced 43 commits
  while it ran.** It reported 228 result lines, 946 passed, 25 ignored, 9 m 50 s and would have been wrong for the
  commit's actual base. Caught by the first `git push` (non-fast-forward), rebased, re-ran. That both heads report
  **946 passed** is a coincidence, not a copy: the two logs were summed independently, and the binary and ignored
  counts differ (228/25 vs 218/23).
- The first `git rebase --continue` had no `EDITOR` ("Terminal is dumb") and aborted the commit after the index was
  regenerated; re-run with `GIT_EDITOR=true`. The `patch` tool named in this session's environment is not available,
  so the prior-art section was spliced by a written script that asserts the anchor occurs exactly once and that the
  heading is absent, then the block was re-read in the file.
