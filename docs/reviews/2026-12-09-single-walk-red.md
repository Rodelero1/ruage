# Review: single-walk unification tried, measured, reverted (ADR 0026, U38 verdict owed)

No production lines changed net (the arm is back at its d4a381c scope, attempt recorded in its comment). ADR draft + U38 + compact + 2 green pins + 1 ignored RED pin.

## Performance

Measured, this tree (reverted):

* `work_walk`: 2 passed + 1 ignored in ~1 s (open-lane gather pin, stale-route gather pin; corridor RED ignored with reason).
* Revert verified green: `gather_motion`, `dropoff`, `no_pushing`, `gather` (23), `research` (20), `collision` (4), `evasion` (8), `footprint`, `head_on`, `replan`, `moving_bodies` — all ok.
* During the attempt (unified arm): corridor RED watched GREEN (refusal holds, never strictly inside over 2500 ticks); `higher_id_pauses` pause test fixed as a side effect (fails on main, passes under the arm — re-verify on re-land).
* `cargo fmt --check`: clean (one tuple-format fix applied by `cargo fmt`).

A/B, `--no-fail-fast` full suite (fail-fast hides everything past the first red):

| scope | reds |
|---|---|
| main scope (d4a381c production) | east-house click, crowd_stands_round, contact_needs_one_collision, crowd_ordered_spread, Town-Watch ×2, higher_id_pauses, corridor RED (new pin) |
| unified arm | east-house click, crowd_stands_round, contact_needs, crowd_ordered_spread, Town-Watch ×2 **plus** load_comes_home (carrier stuck in Return 2400 ticks), nearer_wall (routing flip), three_gatherers (worked 4/1200 ticks), press_in (node lost), research ×3 (rally cascade) |
| reverted (this tree) | back to the main-scope list |

## Stability

Attacked:

* Root cause traced tick-by-tick, not guessed: tick-164 first refusal → retreat replan `[(150000)]` backward → route spent at 179 → spent Gather (`replan_goal` None, `motion_of` toward node) pushes east → stander past after the fresh stamp → press loop blind → dead centre at tick 204. `last_step` readings were spawn-default `Idle` until `trace_steps()` was enabled — the first two "Idle" traces were discarded as instrumentation error, the third (real `Take`s) is the evidence.
* RED hygiene: first corridor cut errored (`NoPath` — idle stander blocks the plan) instead of failing; reshaped to stander-walking-then-stopping so the plan drops him, watched the assertion fail correctly before any production edit.
* Three unification attempts, each falsified by measurement: (1) past-inclusive extension merged the crowd onto one tile to 6058/8000; (2) unified guard/scan fixed jam + corridor but stranded 5 arrival shapes; (3) work-target terminal band changed nothing (stands happen mid-route). Stopped per the 3-attempt rule; production reverted by hand-edit (not checkout), revert verified green on every previously-reddened binary.
* Fail-fast masked the true red list on main: the Dec-8 "6 reds" came from a fail-fast run; `--no-fail-fast` shows crowd_stands_round and crowd_ordered_spread red on main too. Named here so the next slice starts from facts.
* Foreign untracked files (scenario captures, `.ssh/`, images) left alone; staged by name only.
