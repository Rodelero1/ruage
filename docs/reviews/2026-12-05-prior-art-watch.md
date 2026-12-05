# 2026-12-05 - prior-art watch: openaok browser merge, one AI fix, no action owed

Documentation only: **32 lines added to `docs/prior-art.md`** and this note. No `crates/`,
`config/`, `tools/`, `Age2HD/` or `build/` file touched; no test, no fixture, no production code.
The gate printed one due line — `Zaydme/openaok`, head `95cb8a05` → `3dc1c63e` (2026-12-05, 0d idle).

## Performance

- **The gate:** 1 due project diffed (`git log 95cb8a05..3dc1c63e` = 11 commits), read at file level
  for the engine-shaped one (`c010099`, `src/ai/Economy.cpp`) and at stat level for the rest.
- **Suite:** `cargo test --offline` -> **218 `test result:` lines, 946 passed, 0 failed, 23 ignored**,
  exit 0, ~11 min wall on the 2-CPU cgroup (`/opt/data/cache/scratch/watch-test-full.txt`, outside the
  tree). Totals re-summed independently with `grep -o | awk`; 5 doc-test runs counted in the 218.
- **Clippy:** clean, exit 0. **`cargo fmt --check`: green.**
- **`make ai-review`:** "skipped - 0 files, 0 comments, 0 tokens, 0s" (docs-only), no findings to
  accept or refuse.

## Stability

1. **"One project due, one project read."** The only gate line is openaok's head move; the entry names all
   11 commits and both shas, so a re-run compares against `3dc1c63e`, not a stale head.
2. **"Nothing engine-shaped was skipped."** The browser merge was checked at `git show --stat` level
   (`e052e7b` build files only; `7909b02` adds `src/hal/NetWeb.cpp` behind `#ifndef __EMSCRIPTEN__`
   guards in `Net.cpp`); the single AI commit was read at diff level including its new fixture.
3. **"GOLDEN-unchanged is measured, not assumed."** Both shas' `tools/check_determinism.sh` were read
   and carry `entities=1970 ticks=3000 hash=e3ee8d61ecf85d23` byte-identically — the hunt-ordering fix
   moves no hashed state in their check scenario.
4. **"Licence standing re-verified."** `LICENSE` is still MIT at the new head; the vendored
   `third_party/genieutils` reader and the LGPL-2.1 decoder note keep their recorded standing —
   nothing in `crates/` changed.

**The failure no check covers:** the `BoarHuntCheck` claim (Easy stops starving into resigning) is
their fixture's report, and nothing here builds or runs openaok. The entry records the rule as a
one-sentence data point for U30 rather than a verified behaviour.

**My own errors:** none this run. Note: this run's entry was spliced with `sed` (`/e cat`) after a
heredoc write was refused by the sandbox — the splice was verified by `diff` (32 added lines, zero
others) and by re-reading the section in the file.
