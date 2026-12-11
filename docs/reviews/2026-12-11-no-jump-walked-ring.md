# 2026-12-11 — ADR 0027 amendment: no jumps, walked ring seating (placement removed)

Amendment 2026-12-11 to the signed 2026-12-10 record: Rule 2 placement is the jump license and is
deleted. No `entity.position` write answers an arrival. Seats are walked walk-goals on a continuous
ring at `node_radius + own*95/100`, any angle, corners allowed; refused only when a body holds the
candidate or its tile is blocked. At-node arrivals work where they stand (touching takes are legal,
overlap never lands); seats fire only for the refused stood queue short of the node. The wait answers
only true overlap (a fallback that never fires). Kept: working man never moved, all-held wait shape
with same-kind retarget on the 40-tick rhythm, full carrier goes home. Old 0-vs-601 walked-seat number
is void.

## What changed

- `crates/sim/src/lib.rs`: `arrival_seat` rewritten from 4 faces + outward jitter (50 tries) to the
  continuous grown-box perimeter (step `scale/20`, ordered by distance to the arrival, single radius,
  no jitter); already-on-ring guard (Chebyshev depth == grow at a free spot stays, no re-seat walk);
  made `pub` for the direct margin pin. Margin itself unchanged (`grow = node_radius + own*95/100`).
- `crates/sim/src/world/step.rs`: seat application changed from position write (+ route clear) to
  `plan_path` walk-goal routing (`put_route`, never a write; no route on plan failure). Seat trigger
  narrowed to the refused stood queue short of the node (`queued && !at_node`); at-node arrivals work.
  Wait narrowed to true overlap (`body_holds`, strict `<`); touching takes proceed.
- `crates/sim/tests/no_jump.rs`: new RED→GREEN speed-cap pin
  (`a_gathering_crew_never_exceeds_its_speed_cap`: Euclidean displacement per tick `<= speed/tick_rate`
  for every live unit, all tasks); header restated to walked seats.
- `crates/sim/tests/gather_press_in.rs`: margin pin restated to call `arrival_seat` directly with a
  crafted touching arrival (taking positions no longer sit on the ring since men take at contact on the
  way in); header notes walked amendment. Other pins untouched.
- `docs/adr/0027-no-jump-tight-ring.md`: amendment 2026-12-11 (placement deleted, walked ring, trigger +
  wait narrowing, take-gate deadlock pin named); sign-off checklist extended (2 boxes open).
- `docs/next-step.md`: compacted to this step (prior blocks moved to history).

## Performance (measured)

- RED watched failing on the pre-fix tree: speed-cap violations
  `[(29,131,3409,800), (62,134,37174,800), (786,131,9220,800), (980,135,36818,800), ...]` vs 800 step
  (placement teleports, up to 37,174 raw in one tick). GREEN after: `no_jump` 3/3 ok.
- Take-gate deadlock introduced by the first walked cut (seats preempting work while touching):
  `two_villagers_on_one_node_cannot_take_more_than_it_holds` red on this tree (tree left at 20000,
  hp stuck at 19 with both men standing) while green on clean HEAD `47466a0`; fixed by the
  queued-only seat trigger + overlap-only wait + touching takes. Now `gather` 23/23 ok.
- Full `ruage-sim` suite `--no-fail-fast`: the 7 pre-existing reds only, named — east-house click
  (`a_click_on_a_house_from_the_east...`), `crowd_ordered`, `crowd_stands_round`, contact
  (`a_walk_ends_at_contact_only_when_the_target_is_all_it_touches`), `higher_id_pauses`, Town-Watch
  x2 (`town_patrol_stacks...`, `town_watch_widens...`). `two_villagers...` green again. 0 new reds.
- Pin suites green (timed, same box): `gather_press_in` 6/6 in 33.9 s, `no_jump` 3/3 in 15.6 s,
  `gather` 23/23 in 5.3 s, `gather_all_held`, `work_walk`, `replan`, `evasion`, `gather_motion`,
  `gather_touching`, `gather_continuous`, `gather_contact`, `one_place_per_man`, `no_pushing`,
  `overlap`, `head_on`, `collision`, `moving_bodies`, `move_goal_floor` (spot-checked, all ok).
- `cargo clippy --offline -p ruage-sim --all-targets -- -D warnings`: clean (fixed
  `collapsible_if` in the ring guard, `unnecessary_min_or_max` in the speed-cap pin).
- `cargo fmt --check`: clean.
- No headless A/B run: the course must diverge by design (placement teleports replaced by walks;
  plans now include seat routes, positions differ from the first seat on). The probe that decides
  this slice is the speed-cap RED→GREEN above (same seed 7, same 6-man scene, max 37,174 → 0
  violations), plus the take-gate RED→GREEN (new red caught by the suite, fixed here).

## Stability (attacked)

- Speed gate kept for every task: the new pin watches all live units (gatherers) over 2,400 ticks;
  mates/formation walk-over still exempted (villagers never mates, so the exemption covers nothing).
- No new overlap: `a_gathering_crew_never_lands_inside_a_standing_body` still green (end-state form);
  `crew_separates_in_a_crowd_race` (5,934 overlapped taking-pair ticks with the seat disabled) still
  green with 0 overlap ticks; touching takes explicitly allowed, strict-inside refused.
- Margin held: direct `arrival_seat` call returns Chebyshev depth exactly 13800 (`node_half 10000 +
  own 4000*95/100`); under exact growth it would be 14000 and the pin fails.
- Blocked ground still refused: `arrival_seat_refuses_blocked_ground` green (ring candidates on the
  blocker's tile refused); no `clearance_at` fit test by design (−200 face, bodies overlap tiles).
- Working man never moved: `arrival_seat` returns `None` once `progress > 0`; `arrival_working`
  keeps the all-held wait off him; the take-gate pair (one wood, two villagers) empties the tree and
  banks exactly one.
- Brimming carriers and retarget rhythm untouched (same `STALLED_TICKS` grid, same
  `nearest_like_free` shape); `gather_all_held` 4/4 green.
- Wall pin (U40) untouched and still scoped: `body_clearance_unworked` measures the worked tile out,
  `body_clearance` strict elsewhere.
- OCR (`make ai-review`) unavailable on this box: `ocr` binary present but no LLM endpoint configured
  (`resolve LLM endpoint: no valid LLM endpoint configured`). Named as skipped, not as passed.

## Accepted / refused

- Accepted: walked ring with touching takes (the deadlock pin forced it: seating workable at-node
  arrivals starves fell and take); seat trigger queued-only short of the node; wait overlap-only
  (fallback); direct `arrival_seat` margin pin (taking positions no longer sit on the ring).
- Refused: keeping placement for at-node arrivals (jump license, 37,174 vs 800 measured); seating
  workable at-node arrivals (deadlock: hp 19 then takes starved); waiting on touching (deadlock:
  on-ring touching wait starves takes); outward jitter / face order (replaced by continuous ring
  ordered by distance to the arrival).
- Owed: owner sign-off on amendment 2026-12-11 (rule landed here test-first, signature pending);
  `make decision-index` already regen (index unchanged, 277 rows); live files regen no-op (bank-owned).
