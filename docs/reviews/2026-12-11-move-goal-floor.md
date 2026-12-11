# Review — target-less goal floor, restated as stand-vs-arrive (2026-12-11)

Test-only slice + compact refresh. No production lines touched.

## What changed

- `crates/sim/tests/move_goal_floor.rs` (new, 2 tests): the Spec-gap finding (1) restated. The 0.000
  stack does not reproduce on this tree, so the file pins what the tree actually does, in both
  orderings of two villagers sent to one tile:
  - staggered (second ordered while the first still walks): the waiter stands at contact with its
    `Move` order live — P5 ruled stand-and-retry — measured 11,495 raw against the 8,000 reach;
  - idle-separated (first already Idle): the second arrives at contact and goes Idle.
  Both assert the shared floor via the pair's own `reach_between` ruler, never a constant.
- `docs/next-step.md` OPEN block: prior-implementation lines refreshed to `motion.rs:535-567`
  (`replan_goal`), `:628` (`on_goal` unit-target-only), `:649-695`, `:950-995` (seat-holder refusal),
  `step.rs:1876-1900` (P5 finish arm); measures refreshed to HEAD `27dba71`, 672-test suite state,
  and the restated finding; `overlap.rs` staggered-8 noted green.
- The first draft of the fixture asserted the staggered waiter goes Idle. Watched failing
  (`the second arrival never finished`): A Idle on the goal centre `(610000, 410000)`, B at
  `(601750, 418000)` still in `Task::Move`. That failure named the mechanism — arrival correctly
  withheld on a held goal — and the restate pins it instead of fighting it.

## Performance

- New fixture: 2 passed in 1.27 s.
- Focused pins (overlap, collision, head-on, gather-contact, one-place, replan, moving-bodies): all
  green; slowest bin replan 16.19 s.
- Full suite online `cargo test -p ruage-sim --no-fail-fast`: 672 passed, 0 new failures — baseline
  670 + 2 new (0% behavior delta, no production lines to move the number).
- `cargo clippy -p ruage-sim --all-targets`: clean. `cargo fmt --check`: clean after one formatting
  pass on the new file.

## Stability

- Attacked: both orderings (staggered vs idle-separated), the floor assertion itself (Euclidean
  squared vs the pair's `reach_between`, touching counts per U36 `<=`), and the end-state
  expectation (Idle vs order-live `Move`). The `still_walking` assert pins the P5 stand so a future
  arrival-shortcut cannot silently start finishing walks onto holders.
- Blast radius is zero: no `crates/` production file changed, so no walk, gather, build, or replan
  path can behave differently. Suite confirms: the same 7 pre-existing reds before and after
  (east-house click, crowd_stands_round, contact_needs_one, crowd_ordered, Town-Watch x2,
  higher_id_pauses), named in both logs.
- OCR round skipped, with reason: `ocr_review` preview on this workspace lists 203 changed files,
  202 of them untracked game-install/scenario/image junk, so a workspace review would read the
  wrong tree. Replaced by a manual read of the exact arms the pins rest on (`replan_goal`,
  seat-holder refusal, P5 finish arm — file:line in the compact). Accepted: none outstanding.
  Refused: n/a — nothing to accept or refuse from a skipped run, stated here instead of silent.
- Gate deviation recorded: the repo's `cargo test --offline` gate (full and `-p ruage-sim`) fails
  on this box with `no matching package named serde found ... required by ruage-fixed`, even for
  previously-green targets; `cargo fetch` succeeds, so this is offline resolution breakage, not a
  code red. The numbers above are online `cargo test -p ruage-sim`.
