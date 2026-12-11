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
