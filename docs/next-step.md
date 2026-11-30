# OPEN — defect row 1: plan's body filter goes DE (owner, 2026-11-30)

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
