# OPEN — delete-on-signoff, D240 first (owner ruling 2026-12-11)

**Ruling:** once any decision is reviewed and migrated to an ADR, its bank row is deleted upon signing. D240 goes first: the retire-never-delete rule is itself retired by the migration record.

**Prior implementation (what this changes):** `docs/archive/decisions-2026-11-24.md:5455` D240 keeps every dead rule with a pointer; `tools/decisions.py:check_shrink` refuses any commit that loses an id; `docs/decision-areas.toml:263` files D240 under Project process; `docs/adr/MANIFEST.md:92` lists D240 as pending; `docs/live/conflict-table.md:67` C10 grants a one-time live-rewrite break with the archive preserving every row.

**Tests pinning it:** `tools/test_decisions.py::TheCorpusNeverShrinks` — lost ids refused, gained ids fine, empty baseline fine. New pin owed: signed-row deletion allowed.

**Measures today:** archive `docs/archive/decisions-2026-11-24.md` 8296 lines, D240 section lines 5455-5487, D242 starts 5488; live D240 at `docs/live/project-process.md:601`; `python3 tools/decisions.py --check` currently reports DANGLING rows for already-signed deletions (D09-D18 etc.).

**Next:** 1) RED pin: signed-row deletion allowed, watched failing; 2) GREEN: `check_shrink` exemption for MANIFEST-signed ids; 3) ADR 0028 delete-on-signoff (D240 migrated), MANIFEST row, delete D240 bank section + areas line, regen index + live; 4) review note with Performance + Stability, commit by name, push.

# OPEN — push walked-ring slice + sign ADR 0027 amendment 2026-12-11 (controller owed)

**Where this stands:** `5c04c18` committed on `main`, ahead of `origin/main` by 2 (`47466a0` test pin +
this slice); push fails on this box (host key verification, no rights) — push via controller, then owner
sign-off on the amendment (2 checklist boxes open in 0027). Full suite back to the 7 pre-existing reds,
0 new (take-gate pair green again after the queued-only trigger + overlap-only wait).

**Next:** controller pushes `47466a0` + `5c04c18` to `origin/main` (verify merge-base, fast-forward); owner
verdict on amendment 2026-12-11 (sign); on sign check the 2 boxes, `make decision-index`, regen live files.

# LANDED — reword ADR 0027 to no jumps, walked ring seating (placement removed)

**Prior implementation (what this changes):** `crates/sim/src/world/step.rs:50-60` placement write (`entity.position = point`, route cleared; comment claims walk guard owns steps); `crates/sim/src/lib.rs:3520-3639` `arrival_seat` — 4 faces nearest-first, 50 tries exact then outward jitter, `grow = node_radius + own*95/100`, refuses `body_holds` + blocked tile, no clearance fit; `crates/sim/src/world/step.rs:1719-1724` seat trigger (`at_node || queued`), else all-held wait/same-kind retarget on 40-tick rhythm, brimming-carrier guard; `crates/sim/src/world/motion.rs:800-815` segment no-jump guard + deeper-press refusal.

**Tests pinning it:** `crates/sim/tests/no_jump.rs` — corridor never-inside + gather crew never-lands-inside (restated end-state form; header admits seats as destination-validated placement); `gather_press_in.rs` (margin + race), `gather_all_held.rs` (rhythm + carrier + outcome), `work_walk.rs` corridor, `replan.rs` rester, `evasion.rs` goal.

**Measures today:** HEAD `47466a0`, tracked tree clean (`git status --short` untracked-only); placement jump measured seed-7: seated man 2,896 raw in seat tick vs 800 step; old walked-seat 0-vs-601 number void — re-measure on this tree; full-suite baseline re-run owed before prod edit.

**Next:** 1) reword ADR 0027 (no step crosses a standing body; seats are walked walk-goals on continuous ring, corners allowed; keep working-man-never-moved, all-held wait/retarget, full-carrier-home) + `make decision-index`; 2) RED speed-cap test (`dist <= speed/tick_rate` every tick, all tasks incl. seats) watched failing; 3) replace placement write with walked ring seats, walk via route, re-measure; 4) review note with Performance + Stability, commit by name, push.
