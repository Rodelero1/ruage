# Arrival placement is already the rule: the pin, the probe, and the stale sentence

**Date:** 2026-11-30 · **Branch:** `de-pathfinding` · **Task 4 of the DE-pathfinding plan** (`feat: arrival places crews apart`)

## What this slice found (verify, don't assume)

The brief assumed jam-row behavior ("expect FAIL: all men on ring tile") and
ordered `place_near_node()` built fresh into `placement.rs`/`gather.rs`. The
tree contradicts the premise, and the contradiction is load-bearing:

- `place_apart` (`crates/sim/src/world/placement.rs:60`) **is**
  `func_002699A0`'s procedure: step out by the pair's radii plus a hundredth
  (`out + scale / 100`), one of four sides picked per attempt, fifty tries,
  first candidate that is on-map, walkable, clear of ground (`clearance_at`)
  and clear of every other body wins. Used at spawn (`orders.rs:254`); pinned
  by `spawn_apart.rs` (needs the generated pack, skips here).
- `arrival_seat` (`crates/sim/src/lib.rs:3311`) **is** the gather-arm arrival
  rule (D356's ruling 1, D357): the node's grown box is the contact surface,
  its four faces the four sides, the seat offset **along a face** by the
  pair's radii plus a hundredth, obstructed (`body_holds`) refused. Wired into
  the gather arm (`step.rs:1663`), measured when it landed (pile halved,
  deepest pair still a full footprint — a `Return` walker, not an arrival).
- So there was no behavior to write. A rewrite of the gather arm onto the
  random-side shape would REGRESS: D357 measured a radial step pulling men
  **0.024 tiles** off the node's face, so they stopped taking. The face clamp
  is what keeps a seated man working, and it stays.

The slice is therefore a pin, not a port: one running test, one corrected
sentence, zero behavior change. `place_near_node` as a symbol does not exist;
the rule lives as `arrival_seat` (gather arm) + `place_apart` (spawn). The
rename is declined here — the frozen bank and `docs/live` cite `arrival_seat`,
and a rename is churn with no behavioral content. If the plan wants the name,
that is a follow-up order, recorded in the task report.

Binary spot-check on this box (the brief's proviso — record what was read):
`objdump` on `/app/ruage/Age2HD/AoK HD.exe` (ImageBase `0x400000` confirmed via
PE header, so `func_002699A0` = vaddr `0x6699A0`): code is present at the
address, a long function (27 calls in the first `0x440` bytes, body extends
past `0x669E00` — consistent with the 80-line decomp), and `0x6697C0` shows a
`cmp eax,esi` dispatch chain. No byte contradicts the D357 reading (side step
`ext_a + ext_b + 0.01`, 4 sides × 50 tries, obstructed refused); no literal
(loop bound, 0.01 constant) was re-derived at this resolution. Smooth nothing:
the D357 reading stands as the cited source, this box confirms presence and
shape, not each literal.

## Test first

New `crew_separates_on_assignment` in `crates/sim/tests/gather_press_in.rs`:
two men ordered onto one tree must both take, and while both take stand at
least `ext_a + ext_b + 0.01` apart — the bound read off the world's own radii
(`body_radius_of(a) + body_radius_of(b) + scale / 100` = 8,200 raw here), not
hardcoded. It runs WITHOUT the generated pack (inline four-unit pack + the
real `sim`/`economy`/`resources` configs), so it executes on any box — the
first World-level gather test that does.

Red history: the assignment door's red was watched, not assumed — this file's
header records it ("watched failing at **0 raw** apart") and the D357 note
measured the two gatherers at 0 raw on the D293 tree. A fresh red on the
committed test was attempted by disabling the seat call (temporary local
edit, restored): the test STAYED GREEN. That negative control is evidence,
not failure: in the clean same-side fixture the walk itself separates (steps
cut at boxes, re-plans round standers), and the seat covers corner races the
walk cannot — which is exactly why D357 halved the pile instead of emptying
it. No production line was added without coverage: the production delta here
is a comment, and the rule's coverage is the new pin plus the pre-existing
`spawn_apart` / `two_gatherers_on_one_tree_press_in` pins.

## Performance

Two-man assignment scenario, 2,000 ticks, seed 7 (scratch probe mirroring the
committed test, deleted after the run):

| | `need` (ext+ext+0.01) | closest while both taking | taking ticks | overlap ticks (< need) |
|---|---|---|---|---|
| worktree | 8,200 raw | **19,828 raw (0.99 tile)** | 1,942 / 2,000 | **0** |
| BASE `01a3043` (stash) | 8,200 | 19,828 | 1,942 | 0 |

Byte-identical A/B — the honest result for a pin slice (World-level A/B is
possible here, so none is faked at router level). Probe wall time: **0.16 s**
for the 2,000-tick scenario (debug build), i.e. the pin costs nothing
measurable to keep. Full workspace suite
(`cargo test --offline --no-fail-fast`): worktree **930 passed / 19 failed /
23 ignored** vs BASE **929 / 19 / 23** — delta exactly the new test; all 19
failures pre-exist at BASE and panic on the absent generated pack
(`config/gamedata/units.toml`, D8). `cargo clippy --all-targets -D warnings`:
clean. `cargo fmt --check`: clean (after `cargo fmt`).

## Stability

- Attacked: the seat call disabled (temporary) — the walk still separates in
  the clean fixture (see above); restored and re-verified by `git diff`
  (production delta is the comment below, nothing else). No probe file
  remains in the tree.
- Corrected: `step.rs`'s gather-arm comment claimed "the original hands out
  no seats" two screens above the seat the arm takes — false since D356.1 and
  self-contradictory. Now says no seat is reserved on the way in, and points
  at the arrival seat (`func_002699A0`, D356.1).
- NOT attacked, NOT fixed, recorded for the next slice: `arrival_seat`
  refuses bodies (`body_holds`) but never checks terrain — a face seat can
  land off walkable ground, where `place_apart` would refuse
  (`tile_walkable` + `clearance_at`). Unmeasured, no fixture, no ruling: a
  hypothesis with an address, not a change. Same for 8-seat exhaustion (the
  binary tries fifty; we try eight face-clamped, then jam) and the move-order
  crowd (register's crowd-separation DEFECT row — still open, out of this
  slice's gather scope).

## Fix round 1/5 (2026-11-30, same day)

The review returned Spec FAIL on the pin: the pair fixture's seat-disabled
run stayed green (negative control), so as an arrival-rule pin it did not
discriminate, and the red it cited was a different fixture's history. Fixed:

- **Discriminating fixture committed**: `crew_separates_in_a_crowd_race`
  (`gather_press_in.rs`) - twelve men ring one tree at distance three,
  ordered the same tick, 6,000 ticks. Overlap is the seat's own trigger
  (Chebyshev `dx < own + his && dy < own + his` per taking pair).
- **Watched FAIL (seat call disabled, temporary local edit, restored)**:
  `assertion 'left == right' failed: two men taking from one tree overlapped
  on 5934 taking-pair ticks`, deepest 7,491 raw against the 8,000 two bodies
  need. **PASS (seat live)**: `3 passed` (pair pin, press-in, race), overlap
  0, deepest 8,000 (touching, legal). The pair fixture is kept green as the
  assignment-level pin; the race is the gate.
- **Important 1 closed by measurement, not appeal**: a radial random-side
  variant of the seat (temporary env-gated hook delegating to `place_apart`,
  removed after the run) keeps separation (overlap 0) but costs **29% of
  taking-pair volume** in the race fixture (88,498 vs 123,982). The D357
  "pulls men off the face" defect is re-measured in this slice: the face
  clamp stays because the number says so. The note's "would REGRESS" above is
  superseded by this paragraph.
- **Important 2 filed, not sneaked**: the 50-tries/terrain-refusal gap is now
  **U31** (`docs/mechanics/README.md`, `docs/decision-areas.toml`:
  "Pathfinding & movement") - the full procedure stays unported until game
  evidence or a binary re-derivation rules it. No production change here.
- **Important 3 stands**: binary grounding is presence-and-shape (ImageBase
  `0x400000`, code at `0x6699A0`, dispatch chain at `0x6697C0`), no literal
  re-derived; D357 remains the cited source.
- `tools/test_decisions.py`: 72/73 both before and after the U31 filing (the
  one failure is pre-existing dangling-D corpus, identical at BASE).

## My own errors, in order

1. First red attempt (seat disabled) stayed green — I had assumed the seat
   was the only separator in the fixture. The walk separates too; the
   report's negative control says so instead of hiding it.
2. Nearly wrote a second test pinning the spawn door before checking:
   `spawn_apart.rs` already pins it. Read before writing.
3. Nearly renamed `arrival_seat` to the plan's `place_near_node` for
   literalism — declined: frozen-bank drift for zero behavior.
