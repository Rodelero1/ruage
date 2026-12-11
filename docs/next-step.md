# OPEN — fix Spec gaps on stop-at-contact (review b277e94..0713f31 open, handover)

**Prior implementation (what the fix changes):** `crates/sim/src/world/motion.rs:535-567` (`replan_goal`, spent route still walks at the task's `to`), `:628` (`on_goal` is unit-target-only), `:649-693` (crowded scan, mates walked over), `:950-995` (target-less `Move` seat-holder goal refusal via `reach_between`, touching counts, ejection-outward only); `crates/sim/src/world/step.rs:1876-1900` (`Task::Move` finishes on `reaches`, P5 ruled stand-and-retry when a body holds the goal).

**Tests pinning it:** `overlap.rs` (crowd floor, staggered-8 green), `head_on.rs` (open-field round + corridor sidestep), `collision.rs` (never-inside + arrival), `gather_touching.rs` (ten-men queue), `gather_continuous.rs` (no-overlap + queue exemption), `gather_contact.rs` (floor + convergence), `one_place_per_man.rs` (queue), `replan.rs` (floor + arrival), `moving_bodies.rs` (engagement pause), `move_goal_floor.rs` (new: staggered 2-man + idle-separated 2-man).

**Measures today:** online `cargo test -p ruage-sim` at `27dba71`: 670 ok, 7 pre-existing reds (east-house click, crowd_stands_round, contact_needs_one, crowd_ordered, Town-Watch x2, higher_id_pauses); HEAD `27dba71` in sync with `origin/main`, tracked tree clean; staggered 2-man to one tile: A Idle on the goal centre, B stands at 11,495 raw vs 8,000 reach with its `Move` order live (floor holds, arrival correctly withheld per P5); idle-separated 2-man: both Idle at contact (green); `overlap.rs` staggered-8 green.

**Open Spec findings, worst-first:** (1) RESTATED 2026-12-11: the floor holds in both shapes — staggered B waits at contact with its order live, idle-separated B arrives at contact Idle — so the slice pins stand-vs-arrive, not a 0.000 stack; (2) stopped bodies still go past after fresh-stamp replan (corridor exception generalized to open-field rester chain); (3) press-only-if-deeper refuses one tick late; (4) WaitBlocked + replan thrash + seat-as-write reads as shove; (5) 0024 all-held wait/retarget still not in production.

**Next:** land `move_goal_floor.rs` restated (stand-vs-arrive pins, no production change), then past-generalization and push mechanism; then review note (Performance + Stability), commit by name, push.

# LANDED — ban single-tick walk jumps over standing bodies (ADR 0027 SIGNED 2026-12-10; U39/U40 closed)

**Prior implementation (what the change examines):** `crates/sim/src/world/motion.rs` `move_bodies` (step-time walk: segment + landing guard, refusal = wait-in-place-and-retry, replan only on refused steps); `crates/sim/src/lib.rs` `segment_enters_open_box` slab guard, `crowded_by_node_sitter`; `crates/sim/src/world/step.rs` gather decide arm (all-held wait/retarget with one rhythm, square-refusal rhythm, brimming-carrier guard, seat + stood-queue seating).

**Tests pinning it:** `no_jump.rs` (seed-2400 corridor never-inside; seed-7 walked crew never-crosses - both green); `work_walk.rs` corridor GREEN; `replan.rs` rester (replns <= 4); `evasion.rs` goal (0 repaths); `gather_all_held.rs` (rhythm + carrier + outcome); `gather_motion.rs` pile-up rotation; `gather_press_in.rs` margin + race; `gather_standoff_rule.rs`.

**Measures today:** repro `./target/release/window config --seed 7`. Jump = one walked tick's segment intersecting a standing body's box (all units x all tasks; mates/is_mate is not a formation and grants no walk-through, formations unimplemented so the exception covers nothing). Seats are the game's own placement (destination-validated), extended to the stood queue; overlap budget is the measured inset or zero, never tuned. Baseline binary saved at `/tmp/headless-baseline` (hash 34247fde, repaths 13130, plans 27552).

**Next:** signed 2026-12-10. U39 no-jump + U40 scoped pin (option A, follow DE) landed as `ced5463`; suite back to the 7 pre-existing reds, 0 new. MANIFEST maps U39 to 0027, live files regen below. Push `ced5463` + sign commit to origin via controller (box has no rights).

# LANDED — settle U38-A cost: probe A/B + `|| refused` pin (`c482b73`, pushed, in sync)

**Where this stands:** headless prints `plans=` beside `repaths` (harness, committed); cost A/B recorded in `docs/reviews/2026-12-09-u38a-liveness-first.md` §Settling (origin 21.1 s / 16,739 / 8,431 vs HEAD 36.4 s / 27,552 / 13,130 vs HEAD-minus-refused 24.3 s / 17,587 / 3,399 — 5 runs each, seed-invariant); same-course counters: refused-only is 755 of 62,484 trigger-true ticks (1.2%), so the branch wall delta is course divergence, not probe CPU. Refused-half verdict: KEEP (removal is an unpinned change; share negligible), pinned at arm level only. Mid-route arm pin `a_mid_route_queue_retargets_to_a_free_source_in_reach` RED-without-arm / GREEN-with (holds either half). Finding 4 declined (one of three scans), Finding 5 accepted as deterministic, Finding 3 still needs its A/B before sign.

**Prior implementation (what the change examines):** `crates/sim/src/world/step.rs:1628-1629` (`refused = stalled > 0`, trigger `(arrived || refused)` → `nearest_like_free` → up to 8 `can_reach` whole-map searches); `crates/sim/src/world/motion.rs:639-650` (1.5-tile doorstep on the task's own goal anchor); all-held wait `step.rs:1695-1721` (throttled probe, carry/amount guards); headless prints `repaths` only.

**Tests pinning it:** `work_walk.rs::a_mid_route_queue_retargets_to_a_free_source_in_reach` (mid-route 40-count arm pin: RED with the arm disabled, GREEN with it; holds with and without `refused`, which fires 1.2% of trigger ticks — arm-level only, by measurement); `gather_all_held.rs` (4), `no_pushing.rs` (2, restated retarget), `work_walk.rs` corridor GREEN, `farm.rs` spent-idle.

**Measures today:** review `docs/reviews/2026-12-09-u38a-liveness-first.md` carries behaviour + cost A/B with corrected attribution (same-course 1.2% refused-only share); header at `c482b73`, pushed (`ls-remote` matches).

**Next:** signed 2026-12-09 (see entry below).

# LANDED — single walk, formation only (ADR 0026 SIGNED 2026-12-09; D52/D52a deleted, MANIFEST-mapped)

**Prior implementation (what the change removes):** D52's work-goal exemption scattered in `crates/sim/src/world/motion.rs` (crowded-scan gating, avoid-list only for unit-target, plain-walk anti-penetration arm, seat-holders only for target-less), `crates/sim/src/lib.rs` goal-shift skip for Gather/Build, arrival seats as placement `world/step.rs:46-55`.

**Tests pinning it:** `crates/sim/tests/gather_all_held.rs` — 2 green pins (all-held retarget in reach / wait with order kept); `crates/sim/tests/work_walk.rs` — corridor pin GREEN un-ignored (never inside over 2,500 ticks) + 2 open pins; `crates/sim/tests/no_pushing.rs` — keep-node restated to retarget (watched RED without the fix at 1,024 overlap-take ticks, GREEN with it; D290 take-half superseded at arrival by signed 0024, walk-half stands).

**Measures today:** `e9efc73` on top of `272145f` (0024 slice) on top of `12d76cb` (RED pins). Full suite `--no-fail-fast`: 7 reds, every one named pre-existing (east-house click, crowd_stands_round, contact_needs_one_collision, crowd_ordered_spread, Town-Watch ×2, higher_id_pauses — the last hoped fixed as a side effect, still red as on main). Corridor RED→GREEN (was dead centre at tick 204); all-held 1,444 overlap-take ticks → 0; three-gatherers rotation holds (≥500 bar GREEN); press-in, carrier, research (20), collision (4), dropoff (3) green. `cargo clippy --offline --all-targets -- -D warnings` clean, `cargo fmt --check` clean, `tools/review_check.py` gate passes. Higher-id-pauses side effect did NOT transfer; 1.5-tile doorstep constant measured, not sourced (same class as U38's UNREAD retarget constants).

**Next:** signed 2026-12-09. D52/D52a bank rows deleted, MANIFEST maps D52, D52a to 0026, U38 closed.

# CLOSED — standing friendly villager stack (fixed, levelled, pushed)

**Where this stands:** fix `d4a381c` + this compact, levelled onto `origin/main` (`f49a4c2` stop-at-contact slice — same territory, converged: their fixtures already pin round-not-through; merged by taking their superset assertions and keeping pause/rester-unmoved pins). Their Spec-gap finding (2) — stopped bodies walk past after fresh-stamp replan in the open field — is what this fix closes. Fixtures: 1 green pin + 1 RED→green (`evasion`); restated `collision`, `head_on` open pair, `replan` (merged: floor + chain invariants + pause + rester-unmoved), `moving_bodies` (their engagement bound kept), `group_overlap` (merged: floor + arrival + rester-unmoved), `overlap` newcomer (continuous taking-tick anchor). Pre-existing reds carried, verified identical on pristine main: `contact_needs_one_collision`, `right_of_way` HD-band, `click_on_a_building` east-house, `modifiers` Town-Watch ×2; `overlap` staggered turned GREEN by their goal-floor fix (was the RED spec). Merged suites re-verified green post-level.
**Prior implementation (what the fix changed):** `refusal()` pressed strictly-inside landings through, then `replan_around_bodies` planned from inside (held empty → straight) with a fresh stamp (past) — the 4253/8000 grind. Now the arm refuses strict penetration for plain routed walks (goal/unit-target/work chains exempt) and `plan_path_avoiding` mirrors the held inside-exclusion. Pushed (`d4a381c` production+restates, compact on top; in sync with origin). Their Spec-gap finding (2) is closed by this fix.

# CLOSED — stop-at-contact for walking and gathering (owner: report fixed, pushed)

**Where this stands:** green and pushed (`b2e53b7` production+restates, `9b2bbdd` OCR round; in sync with origin). Both repros off -6209/-1724 red to +0/+1 raw contact; ten-men closest 8016; 0.95 face exact; build 12/12; overlap bin 16.87 s vs 37.27 s baseline. Full suite 213 green with only the 6 triaged pre-existing reds (`replan.rs` fixed as a bonus). OCR adversarial (session-model override): 6 test-hygiene findings, all closed. Standing: 0024 all-held wait/retarget in production; owner call on the next tranche.

# CLOSED — Hammer A landed test-first (owner: proceed, sub-agent loop, OCR adversarial review)

**Where this stands:** Hammer A green and pushed. `6689468` (production: seat-holder refusal + ejection) + `752b8a3` + `e1b25a2` (stale press-rule tests to contact floor) + `706d764` (ejection by box gap per OCR high finding). Both crowd specs off -8000 red; rester chain green; full suite has only the 8 triaged pre-existing reds. Overlap bin 36.93 s vs 37.27 s baseline. OCR review (session-model override, gateway rejects kimi-k2.7-code): 2 findings — high fixed round 3, medium parked with measurement. Standing items flagged in `docs/reviews/2026-12-07-hammer-a.md`: seat-holder trigger past-independence (owner sign-off owed), 0024 all-held wait still open in production, `replan.rs` open-field dodge still owed. Next: owner call on the standing items, then the 0024 production slice.

**Where this stands:** 0018 amended+signed (`1a5846e`, pushed, in sync). Now 0024 the same way: all-held flips jam → wait, with the gather refinement (no same-kind source in search distance → go there instead, else wait, keeps order and retries); rule uniform across every resource kind. Next: land the 0024 amendment edit + review note, commit, push.

**Where this stands:** owner ordered 2026-12-07: amend and sign 0018. Amendment text: settled bodies keep the pair's radii sum as variables (two villagers 0.4, villager+cavalry larger; computed per pair, never a constant); stop at contact, younger around, older continues; corridor exception kept (through the paused one only when no room); no seat → wait (stand, keep order, retry). HD contact-settling verified (box-vs-box, touch collides); HD target-done pile-at-point noted and overridden by the wait ruling. Next: land the 0018 amendment edit + review note, commit, push; then work 0024 the same way.

**Where this stands:** specs encode the ruled floor (both red at exactly -8000 raw, deterministic; 0023 stale 0.172 corrected in place). Rule complete: stop at contact, younger around, older continues; corridor exception kept; settled pairs keep r1+r2 (variables); no seat → wait, gather retargets in-radius else waits. 0018 (no-floor clause) + 0024 (all-held clause) queued for amendment. Next: price hammers A/B/C with numbers.

**Where this stands:** owner verdicts 2026-12-07 — (1) corridor exception KEPT (around when room, through the paused one only when none; D210 stands); (2) WAIT when every seat is held, with the gather refinement (no same-kind source in search distance → go there instead, else wait). Rule now complete: stop at contact, younger around, older continues; settled bodies keep r1+r2 (variables); no seat → wait/retarget. Next: baseline probe (Idle-pair depths in both crowd scenes), then three hammers priced with numbers, owner picks, fix slice test-first as 0018 (+0024 all-held clause) amendment.

**Where this stands:** owner refined the rule 2026-12-07 (replaces "bump"): at contact (2×½ diameters) villagers STOP, the younger walks around, the older continues. "Bump" (my word) meant passing through each other while moving — struck from the vocabulary. Owner also ruled: all resources gather the same way; contradicting ADRs must be amended. Contradictions named: 0018 (no press floor, same-tile gathers accepted, overlap to any depth) and 0024's all-held-jam clause (keeps an overlapped place). Amendments HELD until two verdicts land so they say the final rule once: (a) corridor exception — no room to walk around, binary walks through the paused one (D210), stands or falls; (b) pile or wait when every seat is held. Then priced mechanisms, verdict, fix slice.

**Where this stands:** sources landed 2026-12-07 (`docs/prior-art.md` entry + review note, pushed below). R1 contact-settling VERIFIED for HD/classic (box-vs-box, touch collides; DE fine resolution unread); variables confirmed in-tree (0.2/0.25 → pairs 0.4/0.45). R2 gather shape VERIFIED (manual + retarget + bounds; constants unread). Move fallback INCONCLUSIVE and kept open — and note the tension found: HD's target-done arm permits the pile at the ordered point, which cuts against a strict contact floor. Still owed: owner confirmation of the settled-vs-transient reading, then priced mechanisms, verdict, fix slice as 0018 amendment.

**Where this stands:** owner ruled 2026-12-07 — (1) floor is the pair's own radii sum as variables (two villagers 0.4, villager+cavalry larger), no constants; (2) gather goes to the same source within search distance or waits; "verify from sources first" ordered for both plus the all-overlapped fallback (pile or wait). Background research dispatched (game installs read-only → adjacent OSS/published → /tmp note, then merge into `docs/prior-art.md` dated). Still owed after sources land: settled-vs-transient confirmation (0.172 same-tick jam + ruled D210 walk-through vs 0.4 floor), priced mechanisms, owner verdict, then the fix slice test-first as a 0018 amendment (red staggered spec turns green).

# CLOSED — 0023 amendment signed (fix homed to 0018 amendment, verdict 2026-12-06)

**Where this stands:** owner signed the 0023 amendment and ruled the fix amends 0018 (the no-press-floor clause lives there; no new ADR), not a new record. Next: game evidence for sequential presses + priced mechanisms, then the fix slice test-first against the red staggered spec, landing as a 0018 amendment.

**Where this stands:** owner signed the amendment and ruled the fix lives in the crowd-separation row, not 0023. Status flipped to Signed, decision sentence closed on the home, checklist boxes checked, index/live regen no-op, pushed. Next: the fix slice itself, test-first against the red staggered spec (`overlap.rs::eight_villagers_staggered_to_one_tile_keep_a_stack_floor`), landing in a crowd-separation row.

# CLOSED — 0023 amendment signed 2026-12-06 (stale OPEN closed 2026-12-08)

**Where this stands:** amendment signed 2026-12-06 — goal-press description accepted, fix homed to the crowd-separation row, not here. The 0.172 same-tick jam cited at drafting is stale (corrected 2026-12-07: both orderings settle 0.000); the live floor work lives in the stop-at-contact tranche, both overlap specs green since. This row only closed the stale compact line above; no production lines, no rule change.

# OPEN — villager repro fixtures landed (1 RED spec, 1 green pin), ADR verdict owed

**Where this stands:** both fixtures written test-first, both watched failing. (1) Overlap staggered stack floor: RED as designed - staggered crowd settles at 0.000 (two Idle on (34,34)'s centre) where the same-tick control jams at 0.172; the goal press has no floor when arrivals come one by one. (2) Head-on mid-lane rester: GREEN pin after two fixture bugs were found by measurement (open field dodges - must use corridor; disc detector misses the (0.31,0.50) corner slip - must use the engine's box; dodge replan lands during the rester's walk - snapshot ahead of it). Pre-existing `replan.rs` red triaged: same dodge disease on open row 4, needs the corridor scene. No production lines changed. Next: ADR verdict - 0023 amendment vs new row for the staggered goal-press stack - owner call with this evidence.

# OPEN — repro fixtures for the two villager reports (RED first, no production lines)

**Where this stands:** 0025 signed (`33f0b8f`, pushed). Phase 1 done by code read: plan-time half solid (0023), step-time half ghosts (D210/D213/D320: a body that stops after the route was planned reads as past) + mid-route scan gate (`motion.rs:604`) + replan `held` press-through (`motion.rs:466-484`). Next: overlap stack-floor RED (settled floor 0.1, staggered orders) then head-on chain RED (mid-lane stopper on the meeting scene: pause drawn + replan issued, inside-not-past ≤ 60), watched failing, then triage the pre-existing `replan.rs` red (walker-never-in-reach).

# OPEN — sign 0025 (owner verdict: sign), diagnose villager pass-through/stack reports

**Where this stands:** owner signed 0025 (in progress this slice); two new field reports to diagnose, not fix yet — (1) villagers walking against each other walk through instead of one repathing, (2) villagers still stack. Phase 1 done by code read: prime suspect is the step-time half of the stand-is-solid rule — `is_past` (`lib.rs:3521`) + mid-route scan gate (`motion.rs:604`) + replan `held` press-through (`motion.rs:466-484`). Plan-time half (0023: stands are obstacles) is solid; the ghosting is at step time (D210/D213/D320: a body that stops after the route was planned reads as past). Repro fixtures next, then fix test-first.

# OPEN — W1 answers filed (ask 7 closed), port slice unblocked

**Where this stands:** W1 answers filed black-box (`docs/reviews/2026-12-04-w1-answers.md`): sealed→post-loop fallback 1.70 outside (W1A), open→in-loop accept with arrival-seated 0.39/0.49/0.47 (W1B/C/D; W1D corrected 0.48→0.475). Straight-walk pin landed `f94f077`, pushed. Next: Task 7 STAGE 2 finalize + whole-branch review, then 0025 verdict (still parked on owner).

# OPEN — straight-walk pin (U32 geometry, `route_avoiding`), W1 saves in hand

**Where this stands:** W1 saves arrived and parsed read-only (W1A fallback 1.70 outside wall, Idle; W1B 0.39; W1C 0.49; W1D 0.48, all Idle); W1b redesigned to 5 holders + 1 lone walker (no group order); U37 filed (formations postponed, single-mover pins only); BeautifulRust wired (`rust-best-practices` + `rust-review`). Next: straight-walk pin at the production seam, then W1 answers filing, then Task 7 STAGE 2, then 0025 verdict.

**Prior implementation (what the pin guards):** `Ground::route` (`crates/sim/src/ground.rs:319`), `route_avoiding` (`:332`), `route_with` (`:423`), `solid_rects` (`:355`); sole production caller `crates/sim/src/lib.rs:2118` via `plan_path_with`. Pins today: `crates/sim/tests/ground.rs` 6 tests (`a_clear_walk_is_one_straight_line`, wall, walled-in goal, line-clear, occupant count). U32 fixture (save-verified): 120×120 all-grass, towers (67.5,40.5)/(71.5,44.5)/(75.5,48.5)/(79.5,52.5), walk (63.5,40.5)→(80.625,56.917) 23.7 tiles straight, towers off-lane. Follow-DE ruling `bbca9ba` applies; no new ADR, no glossary change.

# OPEN — S1 closed statically 2026-12-02, W1 authored (owner run + push owed)

**Where this stands:** S1 static dataflow is closed — no debugger, no live
process. Re-carved dump `.text` (0x3195000 B, 5,510 runs, zero gaps),
disassembled all six regions: `0x141077870` arg roles named (ctx, object,
two coords, commit owner, two ints + −1 sentinel), commit/redirect contract
closed (0 = accepted, nonzero = redirected), driver `0x141078d60` three
phases mapped (site 2 in-loop, sites 1/3 post-loop), entry margin confirmed
unscaled in situ, frontier constants read (0.5 / 2²² / −0.01 / 1.0 / 1e-7 /
4.0 / 7.5), 7500 budget consumer found (`0x141079522–541`, flag writer still
open). Evidence: `docs/archive/research/de-s1-epilogue-dataflow-2026-12-02.md`
(+ 7 numbered Win11 asks, only ask 7 blocks the port slice). W1 matrix
authored: 4 scenarios cloned from the U32 fixture, roundtrip-verified,
untracked at `/app/w1*.aoe2scenario` (never commit).
Evidence: `docs/archive/research/de-w1-fixture-matrix-2026-12-02.md`.

**Owed, by whom:**
- Owner (Win11): run the 4 W1 scenarios, return 4 saves (recipe in the
  W1 note; same parse pipeline as U32).
- Push (controller): branch `de-pathfinding` ahead of `main`; fast-forward
  push, no leveling (verify merge-base — `main` may have moved).

Prior compacts below are history.

**Signed 2026-12-02:** ADRs 0023 + 0024 — bank D341/D350/D356/D357 deleted, register smoothing/refinement deleted and arrival narrowed, decision-index + live regen in this commit; push still owed.

**Where this stands:** debugger lost to anti-debug (attach-then-crash even with ScyllaHide;
WinDbg dies the same way). Plan B landed instead: owner's scenario + post-walk save parsed
read-only — 120×120 all grass, 4 outposts + 1 archer, walk (63.5,40.5) → (80.625,56.917),
23.7 tiles straight, towers ~3.8 off-lane. Straight-walk pin is buildable now; epilogue args
(`0x141077870` ×3), entry/frontier stay UNREAD. U32 row updated, measurement filed
(`docs/reviews/2026-12-02-u32-archer-walk.md`). No production change; pin suites + lib last
verified green at `3559c42`; clippy/fmt clean.

**Where this stands:** `arrival_seat` now tries 50 jittered face candidates refusing held bodies and blocked tiles
(first round exact, outward-only xorshift jitter); all-held still jams, no clearance fit test (DE face sits at −200
by design). RED watched on old code (`blocked tile (11,10)`), GREEN on new; race taking-volume A/B identical 41491
vs 41491; pin suites 25/25 + lib 14/14 green; clippy/fmt clean. U31 row ruled/landed; review note filed.

**Owed, by whom:**
- U32 (live attribution): `0x141077870` args + entry/frontier (Task 1 open items). Solver stays until that slice lands.
  Same live session can close U35's X + `0x141075e10` + bit meanings and U34's `+0x78` identity.
- Push (controller): implementer boxes have no SSH; branch `de-pathfinding` strictly ahead of `main`, fast-forward
  push, no leveling needed (verify merge-base — `main` may have moved).

**Where this stands:** all ruled slices that can be built test-first on a pack-absent box are landed, stacked on
`d62a64d`: `9e8ea29` DE-header branch + TEST 45-stand count (U31 evidence), `474bea4` U31 row cites it, `c6d69e2`
U34 gather ×0.95 (taking-volume A/B identical 41491 vs 41491), `1092625` U35 bitmask rows (mechanism + observed
set-1/clear-0, behavior-neutral, rows unhashed). Full suite: same 7 pack-absent IO failures as baseline
(`techs`, `body_boxes`, `immediate_replan`, `planning_round_bodies`, `stand`, `camera`, `frame_cost` — all at
fixture-load lines), zero assertion failures; pin suites 23/23 + lib 14/14 green; clippy/fmt clean.

**Owed, by whom:**
- U31 (owner): evidence ready — ~45 distinct stands at 0.70–2.29, 12 in the touching band alone, no pile; points at
  porting the fuller search. Port slice (50-tries + walkability in seat candidates + taking-volume A/B) starts on ruling.
- U32 (live attribution): `0x141077870` args at `0x14107a06c/118/224` + entry/frontier `0x141059760`/`0x141078690`
  (Task 1 open items). Solver stays until that slice lands. Same live session can close U35's X + `0x141075e10` + bit
  meanings and U34's `+0x78` identity.
- Push (controller): implementer boxes have no SSH; branch `de-pathfinding` at `1092625` is strictly ahead of
  `main` (`f4226d8`) by 14 commits, 0 behind — fast-forward push, no leveling needed.

Prior compacts below are history.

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
