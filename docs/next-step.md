# OPEN — unified touch B, buildings Move-only face+rounded-corner projection (implementing)

**Owner sign 2026-12-11:** ADR 0027 amendment signed (2 boxes checked, status 2026-12-11 added). Rule: no placement writes; seats are walked walk-goals on continuous ring at `node_radius + own*95/100`, any angle; per-tick `dist <= speed/tick_rate` all tasks.

**Prior implementation (what this changes):** `crates/sim/src/world/motion.rs` `target_contact`, `refusal`, `replan_goal`, ground-click path; `crates/sim/src/lib.rs` `wall_point`, `footprint_gap`/`wall_gap`, `legal_standoff`, `goal_of`; `crates/sim/src/world/step.rs` delivery/seat/wait arms. Today face-goals stop short or corner goals cut; true disc-tangent kiss (pillow radius = ring) not yet projected for both targeted and ground clicks.

**Tests pinning it:** `crates/sim/tests/no_jump.rs` speed-cap; `gather_press_in.rs`, `work_walk.rs`, `replan.rs`; 7 pre-existing reds only (east-house click, `crowd_ordered`, `crowd_stands_round`, contact, `higher_id_pauses`, Town-Watch x2).

**Measures today:** HEAD `3f47d1e` (= `origin/main`); dropoff stops ~4155 raw vs 4000 radius with 758 step; box corner leaves ~0.4-radii visible disc gap; P3/D306 one-tile gap reopens (gap bends, kiss wins).

**Next:** 1) RED: villager + scout rounded-corner kiss pins, both click kinds, speed-cap held; 2) GREEN: face+rounded-corner goal projection, buildings Move-only; 3) re-measure one-tile gap; 4) review note Performance + Stability, commit by name, push. Forest/water + `Return` rest-position follow separately.

# LANDED — delete on sign-off, D240 first (ADR 0028 `3f47d1e`)

Bank row deleted on signed migration; D240 gone (archive 284→283, index 276 rows); `check_shrink` excuses manifest-signed ids only. Review `docs/reviews/2026-12-11-delete-on-signoff-d240.md`.

# LANDED — ADR 0027 amendment signed 2026-12-11 (no jumps, walked ring)

Placement write deleted, walked ring seats, take-gate pair green; reviews `2026-12-11-no-jump-walked-ring.md`; commits `5c04c18`, `8b3300c`.
