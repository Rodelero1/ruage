# Review — villager repro fixtures (stack floor RED, rester chain pin)

## What changed (tests only, no production lines)
- `crates/sim/tests/overlap.rs`: new `eight_villagers_staggered_to_one_tile_keep_a_stack_floor` - same eight-to-one-tile scene, orders staggered one tick apart, settled closest-pair floor 0.100 (quarter of the 0.400 standoff).
- `crates/sim/tests/head_on.rs`: new `a_mid_lane_rester_is_answered_by_pause_and_replan` - corridor knights, rester moves after the walker's route exists then stops (the not-past case), asserts the chain ran (pause seen, re-plan issued, rester became past, box-measured inside-while-not-past <= 60).
- No production lines touched. No ADR signed here; the two verdicts below are measurements for the ADR step, not rulings.

## Performance
- Measured: `overlap` bin 37.00 s - 3 passed, 1 failed (new staggered spec: settled 0.000, villagers 9705+9706 both Idle on tile (34,34)'s centre; same-tick control still 0.172 jam, green).
- Measured: `head_on` bin 0.99 s - 3/3 passed, including the new rester pin (chain observed end to end).
- Measured: corridor slip that fooled the first draft - offset (0.31, 0.50) tiles at crossing: box-touch (engine contact), disc-clear 0.59 > 0.50 (old detector). Switching the detector to the engine's box shape turned "never met" into met.
- No acceptance-suite run: zero production lines changed, so no hash can move.

## Stability
- Attacked: the open-field draft of the rester fixture never met - the walker plans round a rester he can walk around, which is correct, not a bug. Forced the meeting in the corridor; then attacked the detector (disc misses the corner slip, box catches it) and the window (the dodge replan lands during the rester's 40-tick walk, before the stop - the snapshot moved ahead of the rester order, which turned "no replan" green).
- Attacked: the staggered stack is settled, not transient - the two coincident bodies are Idle, not passing through. Three others were still walking at tick 400; the stack stands regardless.
- Triaged, not fixed: pre-existing `replan::a_stopped_friend_is_only_walked_through_after_the_replan` is red on the clean tree with the same disease (walker never within reach on the pack map's open row 4 - the walker dodges, so the fixture meets nothing). It needs the corridor scene, not an engine verdict; left untouched.
- Suite state stated plainly: the tree was red before this slice (replan) and is red after (replan + the new staggered spec). Both reds are specs with measurements, neither is a regression - every previously-green test in both bins is still green.
