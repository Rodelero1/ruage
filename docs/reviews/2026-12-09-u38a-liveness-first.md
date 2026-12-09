# Review: U38-A liveness first, then the single-walk arm (0026 re-landed)

Branch: `main` at `e9efc73` (commits `12d76cb` RED pins → `272145f` 0024 slice → `e9efc73` unified arm).
Spec: ADR 0024:14 (all-held wait/retarget, owner-signed 2026-12-07) + ADR 0026 (one walk, owner verdict owed/U38-A chosen).

## Performance

Measured on this box, same generated data throughout (`export PATH=/opt/data/tools/cargo/bin:$PATH`, `--offline`):

* Corridor grind: RED `STACK ... (204, 0, 0)` at Task-2 scope → GREEN (never strictly inside over 2,500 ticks) with the arm live. The grind's own shape: tick-164 first refusal → retreat replan `[(150000)]` → route spent at 179 → spent push east through the stander (fresh stamp calls him past) → dead centre at 204.
* All-held arrival: 1,444 overlap-take ticks of 1,500 → 0 (two RED pins GREEN); no_pushing restate 1,024 overlap-take ticks → 0.
* Three-gatherer rotation holds (test bar ≥ 500 of 1,200 ticks GREEN); press-in, carrier (Return 2,400-tick shape), research rally (20), click-spot single, collision (4), dropoff (3) all green.
* Full suite `--no-fail-fast`: 7 reds, every one named pre-existing (east-house click, crowd_stands_round, contact_needs_one_collision, crowd_ordered_spread, Town-Watch ×2, higher_id_pauses). Full run 7m43s wall.
* `cargo clippy --offline --all-targets -- -D warnings` clean; `cargo fmt --check` clean.

A/B (production at `12d76cb` vs `e9efc73`, same tree otherwise):

| scope | reds |
|---|---|
| pre-change production | the 7 pre-existing + corridor RED + 2 all-held REDs + restated no_pushing RED (4 pins by design) |
| this branch | the 7 pre-existing only |

## Stability

Attacked:

* Root cause traced, not guessed: the corridor grind is a *spent* push (route empty, nothing left to bend) through a *past* stander (fresh replan stamp). The queue freeze is a *refused* stand with the route preserved by the refusal (no arrival, no 40-count) one step short of the seat.
* Four unification shapes measured, three reverted: (1) strict-penetration guard for every task — corridor GREEN but abreast walkers stood (three gatherers 4/1,200; WaitBlocked preserves the route so no count and no re-plan ever fire); (2) spent-push past-exception — corridor GREEN but goal-side queues froze out of retarget reach (2 retarget pins + depleted red); (3) spent replan-goal fallback — rotation GREEN but replans into/around the ring stranded the retarget shapes (exit-corner pullbacks, out-of-reach resets); net-negative, reverted. Landed: (2) scoped to the open field — past stopped bodies refuse only beyond a tile and a half from the walker's own goal, where the arrival's seat/wait/retarget owns the meeting.
* The `higher_id_pauses` side effect from the 2026-12-09 attempt did NOT transfer (still red, same as main) — no claim made for it.
* RED hygiene: corridor un-ignored with no production change, watched failing `(204, 0, 0)` exactly as 2026-12-09; all-held pins watched failing (1,444 overlap-take ticks); no_pushing restate watched failing without the fix (1,024 overlap-take ticks) and passing with it; Task-2-only and walk-in-only intermediates verified green to isolate each regression to its arm.
* Own errors, all corrected in-session: (a) misread a full-suite listing and attributed pre-existing `click_on_a_building`/`right_of_way` binary lines to `dropoff`/`collision` — resolved by re-running with named-test output plus 3× isolated re-runs, all green; no flakiness found. (b) A `git stash pop` with nothing stashed looked alarming — verified benign (tree already committed; markers present; `git status` clean). (c) Read `last_step` without `trace_steps()` twice — it is spawn-default `Idle` when tracing is off, not a decision; discarded both readings and instrumented the decide arm instead.
* Foreign untracked files (scenario captures, images) left alone; staged by name (`motion.rs`, `step.rs`, `lib.rs`, `work_walk.rs`, `no_pushing.rs`, `gather_all_held.rs` across the three commits).

## Fix pass (fresh-review findings, 2026-12-09)

* **Important 1 (unthrottled per-tick probe) — fixed + pinned.** The wait arm now probes only on ticks with `(tick + id) % STALLED_TICKS == 0` and waits silently between. Pin `all_held_retarget_probes_on_a_bounded_rhythm`: retarget lands on the alignment tick (measured unthrottled at tick 71, `(71+9501)%40 = 12`; throttled at the aligned tick). The same rhythm doubles as the stay-before-leaving delay (review Minor 5, closed by the same pin).
* **Important 2 (brimming shadow) — fixed + guarded.** The wait arm now requires `carry < cap` and a live node (`amount > 0`); a brimming carrier falls through to the take arm (`brimming → Return`, or a stand where no drop site answers), and a spent node falls through to the existing retask/finish. Pin `all_held_brimming_carrier_holds_his_order`: a spent-node retask delivers a full load with zeroed progress, and the carrier holds his order instead of wandering. Caveat, both directions verified: with drop sites the take arm preempts the spent retask on the fill tick (the state is then unreachable in play); without them the ring seals probes both ways, so the pin guards the hold, not a retarget — the gate itself is reviewer-directed hardening, suite-verified (full suite still exactly the 7 pre-existing reds).
* **Dead-farm shadow (reviewer-flagged, same class) — fixed + pinned.** A spent farm (`amount == 0`) skips the wait arm; the take arm retasks or finishes (Idle, the AI-visible signal). Pin `a_spent_farm_with_no_free_seat_idles` also asserts no take and no teleport (seat path would move more than a step in one tick), so it pins the arrival, not just the outcome.
* **Minor 3 (doorstep not goal-relative) — deferred to the 0026 sign**, as the scoping question it is. Effect today is degraded liveness at radius-2 goals, not deadlock (`dropoff` green); changing the constant now would need its own A/B.
* **Minor 4 (mid-route guard lacks `!working`) — deferred.** Unreachable today (takers never stand refused mid-route); one line when the owner wants it.
* Own error, corrected: the first brimming pin expected `Return` in a fixture whose pack names no drop sites, so the setup could never reach the state it asserted — rewritten to hold-order after verifying the take arm preempts spent retasks on the fill tick when drop sites exist.

## What this does not do

* Build/Return arrivals keep their own chains (no all-held arm there); uniformity beyond gather is unverified and unclaimed.
* D52/D52a bank deletion + MANIFEST mapping stay queued on the 0026 sign checklist, not this branch.
* The 1.5-tile doorstep constant is measured (0.43 max observed queue vs 6-tile corridor), not sourced — filed as an open pick, same class as the retarget-radius constants U38 already lists as UNREAD.
