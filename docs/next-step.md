# OPEN — U32-U35 ruled DE 2026-12-01 (U31 stays open)

**Where this stands:** owner ruled 2026-12-01: U32 port DE system, U33 DE pause (0.1/0.5), U34 DE (per-site x0.95), U35 DE (bitmask rows). U31 face-clamp stays open. U36 flipped `<=` landed `1c34d79`.
Prior compacts below are history; the todo list is the slices these rulings owe.

**Where this stands:** owner ruled **flip** on U36 (DE touching-trace + HD four-`<=` agree against the live strict `<`).
Implemented test-first 2026-11-30 (this slice): `contact_wedge_operator` rewritten to arrival-on-touch, watched RED
(mover walked onto `(131560, 222000)` under strict), then flipped 3 production lines — `body_touches`
(`lib.rs:3591-3594`, `<` → `<=`), crowded scan (`world/motion.rs:601-602`, `>=` → `>`), body loop
(`world/motion.rs:713`, `>=` → `>`) — watched GREEN. Deliberately NOT flipped (ruling): the object side
(`object_depth`, entry cut, solver `point_inside`, goal hold, spawn separation) — the trace settles range-end
inclusivity only, not DE's per-object verdict (U35), and D306's one-tile gap must stay passable until P3 lands.
`moving_bodies` 7/7 green pre-suite.

**Prior implementation (what the slice changed):**
- Step-time body operator was strict overlap everywhere; arrival needed strict interior.
- Now: exact-touch landing ends a unit-target walk (mover holds the tenth landing `(130796, 222040)`, Idle, ~30
  ticks before the old tick-40 goal arrival). First ten landings never touch, so the path is unchanged.

**Records updated (this slice):** U36 row ruled/closed (`docs/mechanics/README.md:92`); U36 dropped from
`docs/decision-areas.toml` `[unknown]`; 0025 draft contact paragraph + shared-assumption clause flipped;
trace-note consequences closed. 0023's segment paragraph keeps one stale clause (assumed strict contact).

**To do, in order:**
1. Read the full-suite result (`/tmp/u36-suite.log`); on red beyond the known pack-absent failures, revert and report.
2. Review note with Performance + Stability (`docs/reviews/2026-11-30-u36-flip.md`); `cargo clippy`, `cargo fmt --check`, `tools/review_check.py` gate.
3. Commit by name (stage the review note — gate refuses crates/ changes without it), branches level, push via controller.
4. Collect owner verdict on 0023/0024/0025 (0025 now reflects flipped `<=`); Task 7 STAGE 2.

---


**Where this stands:** register `bbca9ba` (2 revoked OURS → 2 new DEFECT rows; U30 filed). Owner ruled 2026-11-30: **pathfinding follows DE**.
Crosscheck `docs/archive/research/crosscheck-2026-11-30-plan-body-test.md` landed, tree cites verified.
Implemented 2026-11-30 (this slice, option b): `Entity.born: u64` at `lib.rs:190`, all 8 constructors init it,
`standing_bodies` filter (`lib.rs:1998-2004`) is now `moved && !just_placed` — no route half.
Full suite 2026-11-30: **944 passed / 2 failed / 23 ignored** (reds the 2 known pre-existing `modifiers` Town-Watch).

**Prior implementation (what the slice changed):**
- `World::standing_bodies` (`lib.rs:1964-2034`): per-plan stander list → `avoid` → `solve` (`geometry.rs:523`) + Closest settle (`ground.rs:456-550`, certified via `verify_path` at `geometry.rs:902`).
- Filter was: skip mover by id; drop box when `has_route && moved`. Now DE: drop when moving, no route half; just-placed reads as not-moving.
- Pins: `moving_bodies` (3/3, incl. 2 new), `planning_round_bodies`, `geometry_*`, `contact_needs_one_collision` — all green pre-suite.

**Measurements (two-wave 11-man crowd, 800 ticks, deterministic seed 7):**
- BASE (`has_route && moved`): repaths=92, overlap pair-ticks=14332, hash `518bd3c151001198`.
- NEW (`moved && !just_placed`): repaths=142 (+54%), overlap pair-ticks=11719 (−18%), hash `bda5789610ba2d2b`.
- Closest pair 0 in both: exact co-location persists (arrival seating — the crowd-separation DEFECT row, not this one).

**Known accepted transient:** a body that *just* stopped reads as moving for one tick (plans compute before the
movement pass). Unfixable in a discrete tick model; documented in the code comment and the review note.

**Register updates (this slice):** deleted the plan's-body-test row (filter ported here; tile-touch owned by the
bounds `<=`-vs-`<` row); narrowed the obstacle-filter row to the remaining caller-mate-list delta
(`FUN_007fe010`, mate-list port unscheduled).

**To do, in order:**
1. Read the full-suite result; on red, revert and report.
2. Review note with Performance + Stability (draft: `docs/reviews/2026-11-30-de-plan-filter.md`).
3. Commit by name, branches level, push. Leave this file for the owner to `/compact`.

No SPEC file in this tree (cited by section only); no changelog file (review notes + register rows are the changelog).
