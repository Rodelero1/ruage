# Review — unified touch B, buildings Move-only face+rounded-corner projection (2026-12-11)

Slice: `crates/sim/tests/building_touch.rs` (new, 5 tests) + pillow pipeline in
`lib.rs` (`push_out_of_target`, `target_contact`/`rounded_entry`, `pillow_touch`,
`pillow_depth`, `building_under`), `motion.rs` (pillow gates for cut/touch/depth),
`sites.rs` (ground clicks on buildings name them), `step.rs` (targeted walks defer
`reaches()`-finish while advancing), `ground.rs` (`object_depth_skipping`).

## What changed

A Move at a building projects its goal onto the footprint grown by the mover's own
radius with quarter-circle corners - face slab to the face offset, corner region to the
arc - and the arrival cut/touch/depth read the same pillow, so targeted and ground
clicks kiss identically: face gap == own radius, corner Euclidean distance == own
radius. Three mechanisms were each watched failing and fixed: the per-tile push-out
oscillated on multi-tile footprints and returned goals strictly inside a neighbour's
grown box (face stopped 504 short); the box touch fired on grown corners (7071 raw
instead of 5000); `reaches()` ended targeted walks a step early and the final landing
lost its Move context (stranded 55 short).

## Performance

- New fixture: 5 passed in 0.93 s.
- Kiss A/B, same generated map (RED run on the pristine tree first): targeted face
  4504 -> 4002 raw against own 4000; targeted corner 7071 -> 5000 against own 5000
  (the old number is exactly sqrt(2) x own - the box cut); ground corner 10770 -> 4000
  against own 4000; ground face holds 5002 against own 5000.
- Full suite `cargo test --offline -p ruage-sim --no-fail-fast`: 677 tests (672 + 5
  new), 671 passed, 6 failed - every one a pre-existing named red
  (`crowd_stands_round`, `contact_needs_one`, `crowd_ordered`, `higher_id_pauses`,
  Town-Watch x2). The 7th pre-existing red (east-house click) flips green on this
  slice; baseline re-verified red with the change stashed. 0 new reds.
- One-tile gap re-measure green: `both_bodies_take_the_one_tile_gap` (villager 0.20
  and trebuchet 0.50 through the gap) and `a_big_unit_walks_through_a_one_tile_gap`
  pass; `building_passage` 10 passed in 2.44 s.
- Speed gate held on all four kiss walks every run (max per-tick dist <=
  speed/tick_rate, pinned in-test); no position-write placements anywhere in the slice.
- `cargo clippy --offline -p ruage-sim --all-targets -- -D warnings` clean in 3.79 s;
  `cargo fmt --check` clean. Related bins green: `click_on_a_building` 3 passed in
  0.77 s, `body_clearance` (D176) green in-suite.

## Stability

- Attacked: both click kinds (targeted WalkTo + ground WalkTo-None through the same
  `building_under` projection; Move-to-tile shares the path), both body sizes
  (villager 0.20, scout 0.25), face and corner, advancing vs stalled vs on-goal
  arrival, tree-leaning corners (verified-free exterior required - a blocked last
  step strands legitimately, named in the helper), and the D176 floor (every contact
  rounded outward and netted clear; `body_clearance_unworked` green).
- Untouched by gate, not by luck: forest/water (Resource targets keep the box cut),
  Return rest-position/dropoff (Return task keeps the box), guard switching, Hunt /
  attack-move / patrol (fighting arm unchanged), farms and untouched foundations (no
  solid boxes - projection is a no-op), TC yard (walkable, outside every grown box).
- Failure modes hunted, not assumed: the grown-vertex trap (fallback arrival stranded
  walks on the corner - fixed by rounded-inside test + pillow depth advance), the
  `reaches()` early finish (fixed by advancing-only defer), the push-out oscillation
  (fixed by union candidates + bounding faces). The east-house flip is a genuine fix:
  symmetric pillow entries replace the axis-asymmetric box cut; its band
  (radius..=radius+step) holds from the east now.
- Own errors, stated: the first corner clicks landed inside the footprint and pinned
  face behavior instead of corner (caught from the 7071 reading, moved to exterior
  clicks); the 55-short strand was blamed on the cut before the `reaches()`+Idle
  mechanism was found; a wrong-corner branch in the top/bottom entry was caught in
  self-review before compiling; test count is 6 failed tests across 5 targets, not
  "5 failures".
- OCR round: UNAVAILABLE on this box - `ocr_health` reports no LLM endpoint configured
  (`OCR_LLM_URL/OCR_LLM_TOKEN/OCR_LLM_MODEL`, `~/.opencodereview/config.json`, or
  `ANTHROPIC_*` all unset), so `make ai-review` cannot run here. Replaced by a
  line-by-line self-read of the diff (entry fractions, circle-root fallback arms,
  outward-rounding nets, gate scopes) before commit; findings folded in that pass:
  the top/bottom-entry wrong-corner branch, the `num`/`den` i128-vs-i64 conversions,
  and the dead `object_depth` wrapper were all caught there. Accepted: none
  outstanding. Refused: n/a - nothing to accept or refuse from a skipped run, stated
  here instead of silent.

## Follow-up: adversarial-review findings (2026-12-11, same day)

Seven findings against 8d08d9f; each fixed test-first or rebutted with file:line
evidence. Scope held to buildings Move-only; no position writes.

- Finding 1, blocked-corner strand untested - PINNED, no prod change. New test
  `villager_still_kisses_a_corner_with_a_tree_on_the_diagonal`
  (`crates/sim/tests/building_touch.rs:458`): a tree is planted on the corner's
  diagonal exterior tile - proven blocking, `tile_walkable` false asserted in-test
  (`:492`) so the pin cannot be vacuous - and the targeted corner walk still
  arrives Idle with the centre at least its own radius off the corner
  (dist >= own, no penetration), speed cap held every tick. Result: the diagonal
  trunk costs nothing on this map; a last step through the trunk itself would
  still strand where the ground refuses, which stays the documented legitimate
  strand. GREEN on first run.
- Finding 2, 1-raw retarget cliff on the grown boundary - REBUTTED with a boundary
  test, no prod change. New test `ground_click_on_the_grown_boundary_does_not_name_the_building`
  (`building_touch.rs:538`): a ground click exactly on the grown face
  (`west - own`) leaves the order ground (`target: None`, `:580`), one raw deeper
  (`west - own + 1`) names the house (`target: Some(house)`, `:592`). The cliff is
  the game's own touching rule (`strictly_inside_grown`, `lib.rs`: touching the
  face is clear and only penetration projects), not a fencepost - pinning both
  sides documents it as designed.
- Finding 3, `push_out_of_target` not gated on Building - FIXED test-first.
  RED watched failing: new test `a_walk_at_a_unit_projects_to_the_face_not_the_arc`
  (`building_touch.rs:601`) put a corner-region click (1000 raw past a villager's
  own corner on the diagonal) at a standing villager; the ungated pillow projected
  the goal to the arc `(126829, 546829)` while the unit target's arrival cut still
  reads the grown boxes - a goal the box cut never lands. Fix (`lib.rs`,
  `push_out_of_target` doc + `pillow` kind gate): non-Building targets project
  face slabs only and are validated against the grown box, restoring the pre-B
  goal/cut agreement; units with radius-sized boxes keep working because the arc
  self-invalidates there either way. GREEN after the gate; the same test then
  settles the walk to Idle under the speed cap, which also pins finding 4 for the
  only non-pillow target a walk can name (walks cannot target Resources -
  `check_walk_target` refuses them, `lib.rs:2437`).
- Finding 4, `reaches()`-deferral wider than the pillow (`step.rs`: the advancing
  deferral covers any targeted walk, not just building pillow) - DOCUMENTED, with
  the unit-target arrival above as its pin: the deferral only delays `finished`
  while the walk advances, and the touch/cut still own the arrival, so a
  box-consistent goal (finding 3's gate) arrives Idle. No separate prod change.
- Finding 5, adjacent-building ranking/projection (`building_under` ranks by
  `wall_gap`, ties by entity order; union-face ties by tile order) - DOCUMENTED,
  no pin: needs two adjacent houses plus a click in the grown overlap, setup cost
  beyond a cheap pin, and deterministic tie-breaks already order it. Untouched.
- Finding 6, graze arms unpinned (`rounded_entry`'s graze `None` vs fallback face,
  `lib.rs`) - DOCUMENTED, no pin: pinning a true graze needs a step clipping a
  grown corner square without entering the pillow, geometry beyond a cheap pin.
  Untouched.
- Finding 7, overshoot info - no action, as filed.

  Follow-up numbers: fixture 8 passed in 1.59 s (5 old + 3 new). Full suite
  `cargo test --offline -p ruage-sim --no-fail-fast`: the only failures are the 6
  pre-existing named reds (`crowd_stands_round`, `contact_needs_one`,
  `crowd_ordered`, `higher_id_pauses`, Town-Watch x2) - 0 new reds. The east-house
  flip stays green. Speed gate held on all three new walks (max per-tick dist <=
  speed/tick_rate, pinned in-test); no position-write placements.
  `cargo clippy --offline -p ruage-sim --all-targets -- -D warnings` clean;
  `cargo fmt --check` clean after one line-length rewrap (test-only).
