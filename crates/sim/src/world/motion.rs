//! **The step pass** (D279): one whole step a tick, and four refusals.
//!
//! This replaces `collide`'s ten-answer state machine with the original's own answer to every case:
//!
//! 1. **the order's own target** - a man sent at a body arrives beside it, and never walks through it;
//! 2. **the ground** - a step that lands inside a blocked tile is not taken; the body asks for one new route **at once**
//!    (D332; the original re-plans on every terrain collision);
//! 3. **a body at rest since the route was planned** is *past* (`path+0x10` against `lastMoveTime`) and the mover walks
//!    on - that is what ends a head-on once the loser has stood for a tick;
//! 4. **anything else** refuses the step and **pauses the higher id** for 0.25-1.50 s (`setPause`, `0x8a80ed`-`0x8a8141`),
//!    which is the original's `cmp eax,esi / jle` and the whole of its tie-break.
//!
//! **The step itself is whole.** The owner's rule - *"man stands or walks. No acceleration or deceleration"* - is
//! implemented literally: the body travels exactly `speed / tick_rate` raw units along its polyline, crossing waypoints
//! inside the step and spending each one as it passes. A step ends early only when a refusal stops it.
//!
//! **What is deliberately absent**: the slide, `TakeAtRest`, the avoid set, the step fold, the substituted waypoint and the
//! per-body counters. Every one of them was invented in this tree and withdrawn by D279. The one count that survives is
//! `OFF_GRID_FALLBACK_REFUSALS` - three consecutive refusals before an off-grid goal falls back to its tile centre
//! (owner ruling 2026-12-23) - and it throttles no re-plan (D332).

use ruage_fixed::Fixed;

use crate::{
    Entity, EntityId, EntityKind, SimError, StepDecision, Task, World, integer_sqrt, step_towards,
};

/// The square root rounded **up**: the test for "is this vector longer than the step", so a leg that is 1.4 raw long is not
/// called 1 and let through.
fn ceil_sqrt(value: i64) -> i64 {
    let floored = integer_sqrt(value);
    if floored * floored < value {
        floored + 1
    } else {
        floored
    }
}

/// The square root rounded to **nearest**: what a leg is *charged* against the tick's budget, so a step broken into two legs
/// does not lose a raw unit at each break. One root and a compare, not a second root of `4v` - this runs twice a leg.
fn round_sqrt(value: i64) -> i64 {
    let floored = integer_sqrt(value);
    // Round up when the remainder is past the halfway mark between `f` and `f + 1`: `value - f^2 > f`.
    if value - floored * floored > floored {
        floored + 1
    } else {
        floored
    }
}

/// **How many consecutive refusals before an off-grid aim is given up**, in refusals.
///
/// Owner ruling 2026-12-23: *"3 tries would do"* - an unreachable aim is approached, then skipped fast: on the third
/// consecutive refusal the re-plan aims at the aim tile's centre instead (`replan_after_ground`). Every refusal still
/// buys a re-plan at once (D332); this count gates only the aim substitution, never the re-plan itself.
const OFF_GRID_FALLBACK_REFUSALS: u32 = 3;

impl World {
    /// **The movement pass.** Applies the steps the task layer asked for, in turn order, and answers each one.
    pub(crate) fn move_bodies(
        &mut self,
        deltas: Vec<(usize, EntityId, Fixed, Fixed)>,
    ) -> Result<(), SimError> {
        // Bodies told to pause by a collision this tick: (loser, winner) so the
        // DE ally/other band can be picked at write time. Written **after** the pass.
        let mut pauses: Vec<(EntityId, EntityId)> = Vec::new();
        let mut moved: Vec<EntityId> = Vec::new();
        for (index, id, dx, dy) in deltas {
            // A paused body stands its ticks out and keeps its route: the pause is a timer, not a re-plan.
            // Checked before the zero-delta arm: the task layer hands (0,0) when the next waypoint sits
            // underfoot (`step_towards` gap-0 zero), and gating the countdown on a non-zero delta froze
            // seed 7 tick 1650 as `Idle` with pause stuck at 2.
            let paused = self
                .entities
                .get(index)
                .is_some_and(|entity| entity.id == id && entity.pause_remaining > 0);
            if paused {
                if let Some(entity) = self.entities.get_mut(index) {
                    entity.pause_remaining = entity.pause_remaining.saturating_sub(1);
                }
                self.record_step(index, id, StepDecision::Paused);
                continue;
            }
            // **A man at work does not walk his route tail** (D246: a villager is never
            // nudged off the ground he is working). `decide` hands a taking gatherer
            // (0,0), but the zero-delta route walk below would still step him along a
            // stale tail point past his taking place - one 800-raw step while progress
            // ran, measured in `overlap::a_newcomer_does_not_move_the_working_gatherers`
            // once the age gate stopped the refusals that used to redraw (and spend)
            // that tail. Standing him here is the same stand `decide` already answered;
            // the tail spends when he next walks for a load or a new order, on a fresh
            // route.
            if dx == Fixed::ZERO && dy == Fixed::ZERO {
                let taking = self.entities.get(index).is_some_and(|entity| {
                    entity.id == id
                        && matches!(entity.task, Task::Gather { progress, .. } if progress.raw() > 0)
                });
                if taking {
                    self.record_step(index, id, StepDecision::Idle);
                    self.stalled.remove(&id);
                    continue;
                }
            }
            // A zero delta with route left still walks: the underfoot waypoint spends inside
            // `walk_the_step` (gap-0 arm) and the step budget comes from `speed / tick_rate`, not the
            // handed vector. Only a body with no waypoint left stands as `Idle` here.
            if dx == Fixed::ZERO && dy == Fixed::ZERO && self.next_waypoint(id).is_none() {
                self.record_step(index, id, StepDecision::Idle);
                self.stalled.remove(&id);
                continue;
            }
            // **The step is the body's own `speed / tick_rate`, not the length of the vector it was handed** (D279). The
            // task layer clips its delta at the next waypoint (`step_towards` lands exactly), so a waypoint 287 raw units
            // away arrived here as a 287-unit "step" and the tick walked 287 - a partial step by any measure. The delta is a
            // direction; the length is the rule.
            // A **unit** walks its own `speed / tick_rate`; everything else that moves through this pass - an arrow, a
            // mangonel's stone - is given its step by its own task (`projectile_step`), so the vector it was handed *is* the
            // step. Reading `speed` for those left every shot frozen at its archer's feet.
            let by_task = integer_sqrt(dx.raw() * dx.raw() + dy.raw() * dy.raw());
            let step = match self.find(id) {
                Some(entity) if entity.kind != EntityKind::Unit => by_task,
                Some(entity) => match entity.speed.div_exact(i64::from(self.tick_rate_hz.max(1))) {
                    Ok(step) => step.raw(),
                    Err(err) => {
                        return Err(SimError::Displacement {
                            id,
                            detail: err.to_string(),
                        });
                    }
                },
                None => 0,
            };
            let direction = if dx == Fixed::ZERO && dy == Fixed::ZERO {
                (Fixed::ZERO, Fixed::ZERO)
            } else {
                let length = integer_sqrt(dx.raw() * dx.raw() + dy.raw() * dy.raw()).max(1);
                (
                    Fixed::from_raw(dx.raw() * step / length),
                    Fixed::from_raw(dy.raw() * step / length),
                )
            };
            let mut blockers: Vec<(EntityId, crate::ground::Clear)> = Vec::new();
            let (taken, why) =
                self.walk_the_step(id, direction, step, &mut pauses, &mut blockers)?;
            self.record_step(index, id, why);
            // **A non-past collision buys the mover a route round it** (D281). The original's epilogue for a collision it
            // counted is `"We have %d non-past collisions ... repathing"`: the mover re-plans, and the tiles its own bodies
            // hold are what the plan has to get round.
            //
            // **Only a refused step buys one** (U39): a step that was taken already walks the bend the last re-plan
            // drew, and re-planning it every touching tick is the storm the past rule used to quiet (31 re-plans in
            // 600 ticks against a rester who never moved). The head-on winner keeps his step *and* re-plans on the
            // tick the press refused him - that is what makes a crowd spread rather than stack - and a taken step
            // through the same bodies the next tick replans nothing.
            //
            // **...and only when the mover is the one who must go round** (owner-directed
            // 2026-12-17, the TC-lane sidestep loop). A mover older than every blocker keeps
            // his route: the press floor already left him at contact, and a younger blocker
            // with a walk of his own replans round the older on his own refused step and
            // sidesteps once his drawn pause expires. Re-planning both men round each other
            // every refused tick is the storm that loop measured. The gate is per-tick, not a
            // latch: a blocker who stops being able to give way (a rester, a worker at his
            // node, a goal-sitter) re-opens the re-plan on the next refusal - see
            // `younger_must_go_round`.
            if !blockers.is_empty()
                && taken == (Fixed::ZERO, Fixed::ZERO)
                && self.younger_must_go_round(id, &blockers)
            {
                self.replan_around_bodies(id, &blockers);
            }
            // **A refusal is a count against the order, taken before any re-plan reads it.** Nothing ends the order on
            // it (`finish_blocked_orders` went in D292); the count is what the off-grid goal fallback reads after three
            // refusals (`replan_after_ground`), so this tick's refusal is counted first and the fallback fires on the
            // third refusal tick itself. A taken step clears the count; a paused body never reaches here (the pause arm
            // above continues first), so its count survives its pause.
            if taken == (Fixed::ZERO, Fixed::ZERO) && why.is_a_wait() {
                let waited = self
                    .stalled
                    .get(&id)
                    .copied()
                    .unwrap_or(0)
                    .saturating_add(1);
                self.stalled.insert(id, waited);
            } else {
                self.stalled.remove(&id);
            }
            // **A ground refusal buys one new route at once** - the original re-plans on a terrain collision, with no
            // throttle (D332). The count above decides only what the new route aims at: the same off-grid goal three
            // times running, or its tile centre on the third refusal.
            if why == StepDecision::WaitGround {
                self.replan_after_ground(id);
            }
            // **A walk whose target it has touched is over** (D286): the original's collision block says *"That collision is
            // with our target, so we're done"* and the order ends there. Other tasks that name a target - a gather, a build,
            // a fight - stand beside it and keep working, so only a walk is finished here; their own arrival rules decide.
            if why == StepDecision::WaitTarget
                && matches!(
                    self.find(id).map(|entity| entity.task),
                    Some(Task::Move {
                        target: Some(_),
                        ..
                    })
                )
            {
                self.end_walk(id);
            }
            if taken != (Fixed::ZERO, Fixed::ZERO) {
                moved.push(id);
            }
        }
        // The clock, for the *past* test: a body that took a step this tick is the only thing that makes another body's
        // route stale.
        let now = self.tick;
        for id in moved {
            if let Some(entity) = self.find_mut(id) {
                entity.last_moved = now;
            }
            self.stamp_entity(id);
        }
        // **The loser of a collision is paused (U33 RULED 2026-12-01: DE 0.1/0.5 s).**
        // DE fixed: ally (same player) 0.1 s, other 0.5 s — 2 / 10 ticks at 20 Hz
        // (genie `movement/walk.rs:89-92`). No RNG; first write wins per body per tick.
        let mut drawn = std::collections::BTreeSet::new();
        let rate = i64::from(self.tick_rate_hz);
        for (id, winner) in pauses {
            if !drawn.insert(id) {
                continue;
            }
            let standing = self.find(id).is_some_and(|entity| {
                entity.kind == EntityKind::Unit && entity.pause_remaining == 0
            });
            if !standing {
                continue;
            }
            // DE fixed band: same player 100 ms, other 500 ms.
            let ally = matches!(
                (self.find(id), self.find(winner)),
                (Some(loser), Some(win)) if loser.player == win.player
            );
            let millis = if ally {
                crate::PAUSE_ALLY_MS
            } else {
                crate::PAUSE_OTHER_MS
            };
            let ticks = u16::try_from((millis * rate / 1_000).max(1)).unwrap_or(u16::MAX);
            if let Some(entity) = self.find_mut(id) {
                // **The drawn duration, not one tick less** (D282). The pass stands a body for as many ticks as the counter
                // holds, so writing `ticks - 1` turned the game's own 0.25 s floor into 0.20 s at 20 Hz - measured, the
                // loser's stand fell outside `the_loser_stands_for_the_drawn_pause`'s band.
                entity.pause_remaining = ticks;
            }
        }
        Ok(())
    }

    /// **One whole step along the route.** Travels `step` raw units, crossing the waypoints it passes and spending each
    /// one; stops at the first refusal and keeps whatever part of the step was already walked.
    ///
    /// Returns what was actually walked and the refusal that stopped it (`Take` when the whole step was taken).
    fn walk_the_step(
        &mut self,
        id: EntityId,
        direction: (Fixed, Fixed),
        step: i64,
        pauses: &mut Vec<(EntityId, EntityId)>,
        blockers: &mut Vec<(EntityId, crate::ground::Clear)>,
    ) -> Result<((Fixed, Fixed), StepDecision), SimError> {
        let Some(start) = self.position(id) else {
            return Ok(((Fixed::ZERO, Fixed::ZERO), StepDecision::Idle));
        };
        let mut here = start;
        let mut left = step;
        let mut why = StepDecision::Take;
        // The waypoints this tick's polyline would spend, kept until the step is known to stand: a refused step must give them
        // back, or the body would lose route it never walked.
        let mut spent: Vec<(Fixed, Fixed)> = Vec::new();
        // **Resolved once per step, gated on the mover's own task** (finding 2): whether this
        // walk's target is a farm he is gathering — the exemption at the target cut below.
        // The task cannot change mid-step, so per-leg re-derivation (two `find`s per waypoint
        // for every mover) bought nothing.
        let farm_gather_target = match self.find(id).map(|entity| entity.task) {
            Some(Task::Gather { node, .. }) => self
                .find(node)
                .is_some_and(|thing| self.is_farm_role(thing)),
            _ => false,
        };
        // A walk crosses at most a handful of waypoints a tick; the bound is against a route that somehow never advances.
        for _ in 0..64 {
            if left <= 0 {
                break;
            }
            let waypoint = self.next_waypoint(id);
            let aim = match waypoint {
                Some(point) => point,
                // **No route left, and nothing spent yet**: the task layer's own direction, one whole step of it (an idle
                // body's drift, a shot in flight). If waypoints *were* spent this tick the body has arrived, and the rest of
                // the step is not owed to anybody - continuing along the stale heading overshot a goal by 287 raw units.
                None if here == start => (
                    Fixed::from_raw(here.0.raw() + direction.0.raw()),
                    Fixed::from_raw(here.1.raw() + direction.1.raw()),
                ),
                None => break,
            };
            let (gx, gy) = (aim.0.raw() - here.0.raw(), aim.1.raw() - here.1.raw());
            let gap = integer_sqrt(gx * gx + gy * gy);
            if gap == 0 {
                // Standing on the waypoint already: spend it and carry on.
                if let Some(point) = waypoint {
                    spent.push(point);
                    self.spend_waypoint(id);
                    continue;
                }
                break;
            }
            let take = gap.min(left);
            if take <= 0 {
                // Nothing left to spend on a leg: the loop is done. Without this, a leg whose rounded step is zero spins
                // the whole bound (64 iterations, each scanning every body) on every tick - measured, the acceptance match
                // went from 27 s to 338 s.
                break;
            }
            // **The leg that ends on a waypoint lands ON it** (D337). `step_towards` rounds each axis separately, so a final
            // leg of 800 at a 45-degree heading landed 1 raw unit past the waypoint - measured, one tick of 801 where a step
            // is 800, 1 of 912 walking ticks in `whole_steps::a_walking_villager_takes_whole_steps`. The exact delta is the
            // whole point of arriving.
            let (mx, my) = if take >= gap {
                (gx, gy)
            } else {
                step_towards(here, aim, take)
            };
            // **A whole step is `take` units long, not "whatever the per-axis rounding came to".** `step_towards` rounds each
            // axis separately, so a 45-degree heading at 800 units came out **798** - inside every tolerance except the
            // owner's own rule, which is *"man stands or walks"* and leaves no room for 2 raw units a tick of drift. Rescaling
            // the vector to the step's own length costs an integer square root and puts the error at half a unit.
            // **Compare squares, not floored roots** (D337): `integer_sqrt(640,712)` is 800, so a 45-degree step of (566,566)
            // - 800.44 raw - read as "exactly the step" and was never rescaled. Measured, one tick of 801.295 where a step is
            // 800. The overshoot test is `sq > take^2`, and the scale uses a **ceiling** root so the result is under `take`.
            let square = mx * mx + my * my;
            let (mx, my) = if gap > take && take > 0 && square > take * take {
                let floored = integer_sqrt(square);
                let length = if floored * floored < square {
                    floored + 1
                } else {
                    floored
                };
                if length > 0 {
                    let scale_axis = |value: i64| -> i64 {
                        let magnitude =
                            i128::from(value.abs()) * i128::from(take) + i128::from(length / 2);
                        let rounded = magnitude / i128::from(length);
                        i64::try_from(rounded).unwrap_or(value.abs()) * value.signum()
                    };
                    let (mut sx, mut sy) = (scale_axis(mx), scale_axis(my));
                    // **A step is never zero** while there is ground to cover: a component that rounds away leaves the body
                    // standing for a tick it was asked to walk, and the per-axis rounding did exactly that for a 1-unit take.
                    if sx == 0 && sy == 0 {
                        if mx.abs() >= my.abs() {
                            sx = mx.signum();
                        } else {
                            sy = my.signum();
                        }
                    }
                    // **Never longer than the step**, measured with a **ceiling** root (D337): a vector of (1,1) is 1.41 raw and
                    // `integer_sqrt` calls it 1, so a 1-raw leg passed the "not longer" test and a tick of 800 became 801.4.
                    for _ in 0..4 {
                        let length = ceil_sqrt(sx * sx + sy * sy);
                        if length <= take {
                            break;
                        }
                        if sx.abs() >= sy.abs() {
                            sx -= sx.signum();
                        } else {
                            sy -= sy.signum();
                        }
                    }
                    (sx, sy)
                } else {
                    (mx, my)
                }
            } else {
                (mx, my)
            };
            let landing = (
                Fixed::from_raw(here.0.raw() + mx),
                Fixed::from_raw(here.1.raw() + my),
            );
            // **A step that would end inside the order's own target stops on its face** (D286). The collision with the
            // target ends the order, and the cut keeps the body at the game's contact distance instead of up to one step
            // short of it - which is what makes a gatherer's box gap zero (he is *at* the node) and a walk end exactly at
            // the radius the owner's saves measure.
            //
            // **Open item, read 2026-11-22 and not yet landed**: the binary's arrival arm is gated on the *whole* collision
            // list - `if ((DAT_00de1998 != 1) || (local_dc != 1))` re-paths, and only a list of **exactly one entry, the
            // target** reaches this cut (`0x127d`). So a friend standing on the contact point should not end the walk here.
            // This cut fires only for a landing strictly *inside* the target's grown box, which no acceptance-scene walk
            // does (`pile_probe`: the census is bit-identical with the condition in and out), so it has no witness yet and
            // stays in `docs/next-step.md` rather than in the tree.
            // **A farmer working a farm is not stopped at its touch** (ADR 0035 invariant 4):
            // he works at a spot inside the plot, and crossing the grown boundary of a tile
            // the plot covers is his ordinary walk in — the tree tile under an overlapped
            // plot is refused by the ground clause below, with a re-plan, not by a stand at
            // the target's face with none. This bites only when a footprint tile is blocked
            // by another thing (`solid_boxes` of a farm on open ground is empty, so neither
            // exemption below can fire there): measured, a farmer whose plot overlapped
            // forest stood at the grown corner for 1,200 ticks (`WaitTarget`, no re-plan)
            // and the plot never emptied, so no reseed ever fired — `tests/reseed.rs` and
            // `tests/farm.rs`'s tree-on-the-spot fixture both fail with these exemptions
            // removed, and pass with them.
            if !farm_gather_target
                && let Some(target) = self.find(id).and_then(Self::order_target)
                && target != id
                && let Some(entity) = self.find(id)
                && let Some(contact) = {
                    // The kiss stays Move-scoped (0029 evaluation 2026-12-11): a walk at a building kisses
                    // its pillow - face or rounded corner - while every other task keeps the box cut. Unifying
                    // it stranded the scenario spearman on the arc outside box contact, where melee never
                    // reaches (D142 box-to-box): measured, the enemy town centre kept 2400 of 2400 health.
                    let pillow = matches!(entity.task, Task::Move { .. })
                        && self
                            .find(target)
                            .is_some_and(|thing| thing.kind == EntityKind::Building);
                    self.target_contact(
                        here,
                        landing,
                        target,
                        self.body_radius(entity.unit),
                        pillow,
                    )
                }
            {
                here = contact;
                why = StepDecision::WaitTarget;
                break;
            }
            if let Some(refusal) = self.refusal(id, here, landing, pauses, blockers) {
                // **A refused step is a stand, not a shorter step.** If the refusal comes after part of the tick was already
                // walked - a waypoint crossed and the next leg blocked - the body keeps its starting position for this tick.
                // Anything else leaves a tick that is neither a whole step nor a stand, which is the one thing the owner's
                // rule does not allow.
                why = refusal;
                here = start;
                // Give back the route the dry run spent, in the order it was spent.
                if let Some(route) = self.paths.get_mut(&id) {
                    for point in spent.drain(..).rev() {
                        route.points.insert(0, point);
                    }
                }
                break;
            }
            here = landing;
            // **Spend what was walked, not what was budgeted** (D337). A leg's vector is `<= take` after the rescale, but
            // rounding can leave it a fraction over, and `left -= take` then let a tick exceed its own step - measured, one
            // tick of 801.295 raw where a step is 800, on the tick that spent a waypoint. The length is what the body owes.
            let walked_leg = round_sqrt(mx * mx + my * my);
            left -= walked_leg.max(1).min(left.max(1));
            if let Some(point) = waypoint
                && take >= gap
            {
                spent.push(point);
                self.spend_waypoint(id);
            }
        }
        if here != start
            && let Some(entity) = self.find_mut(id)
        {
            entity.position = here;
        }
        Ok((
            (
                Fixed::from_raw(here.0.raw() - start.0.raw()),
                Fixed::from_raw(here.1.raw() - start.1.raw()),
            ),
            why,
        ))
    }

    /// **Plan the same goal again from where the body stands**, on the tick the ground refused him - no throttle (P4, D332).
    ///
    /// The original's epilogue re-plans on **every** terrain collision (`0x122f`, `0x128b`), so a wall that appears in a walker's lane is
    /// answered at once. This used to refuse a re-plan until the route was twenty ticks old, which left a man standing for up to a second
    /// while the search he needed waited out a timer; the cost of removing it is measured, not assumed.
    ///
    /// The goal is the route's own last point, so a re-plan does not drift toward a tile centre - except the off-grid fallback below,
    /// which aims at the tile centre on purpose after three refusals; a search that fails leaves the old route in place, and the man
    /// stands - which is the original's answer to ground it cannot get round.
    fn replan_after_ground(&mut self, id: EntityId) {
        // **The same goal the body-collision re-plan uses** (2026-11-22, from the review): a spent route is not a spent
        // order, and this path bailing on the empty route left a `Task::Move` walking on its own direction with no terrain
        // re-plan either. The off-grid fallback below still keys on the route's last point when there is one.
        let Some(mut goal) = self.replan_goal(id) else {
            return;
        };
        // **A place the body cannot get to is given up for the tile beside it** (D279; three tries by the owner's
        // ruling 2026-12-23). The last waypoint of a gather route is the worker's reserved place, which is an off-grid
        // point - and a point can sit somewhere no *step* reaches while its tile looks fine. Refused three times in a
        // row (the count is taken before this re-plan runs, in `move_bodies`), the aim falls back to that tile's
        // centre, which is ground the search itself certified. Without this the same hopeless route was re-planned on
        // every refusal for the rest of the match: measured, a woodcutter frozen 1.36 tiles from his tree from tick
        // 100 to 800.
        let stalled = self.stalled.get(&id).copied().unwrap_or(0);
        let scale = self.scale;
        let on_grid = goal.0.raw().rem_euclid(scale) == scale / 2
            && goal.1.raw().rem_euclid(scale) == scale / 2;
        if stalled >= OFF_GRID_FALLBACK_REFUSALS && !on_grid {
            goal = self.tile_centre(self.tile_of(goal));
        }
        let mates = self
            .paths
            .get(&id)
            .map(|route| route.mates.clone())
            .unwrap_or_default();
        let Some(from) = self.position(id) else {
            return;
        };
        if let Ok(points) = self.plan_path(Some(id), from, goal) {
            let last = points.last().copied();
            self.put_route(
                id,
                crate::Route {
                    points,
                    created: 0,
                    mates,
                },
            );
            if let Some(last) = last {
                self.note_farm_stance(id, last);
            }
            self.repath_count += 1;
        }
    }

    /// **A man settled at his work never moves, whichever side of the contact he
    /// stands on**: a gatherer with progress on the task (taking), or a
    /// gatherer/builder whose route is spent (standing at his node/site). One
    /// definition for both sides — the mover-side exemption in
    /// `younger_must_go_round` and the blocker-side arm in `will_give_way` must
    /// agree, or a later task shape added to one copy alone reopens the
    /// stale-route misread on the other.
    fn settled_at_work(&self, entity: &Entity) -> bool {
        matches!(entity.task, Task::Gather { progress, .. } if progress.raw() > 0)
            || (matches!(entity.task, Task::Gather { .. } | Task::Build { .. })
                && self
                    .paths
                    .get(&entity.id)
                    .is_none_or(|route| route.points.is_empty()))
    }

    /// **Whether this refused mover is the one who must go round** (owner-directed
    /// 2026-12-17). He must unless every blocker is younger than him *and* can give way
    /// himself:
    ///
    /// * a blocker **older** than the mover makes the mover the younger of the pair, so he
    ///   replans round the older as today - the older's own refused step drew the pause on
    ///   him, his re-plan sidesteps, and the route executes after the pause expires (the
    ///   paused arm in `move_bodies` stands him, route kept, for exactly the drawn ticks);
    /// * a blocker who **cannot give way** - no live route and no walk left to walk on:
    ///   an idle rester, a man working at his node or site, a finished goal-sitter - will
    ///   never sidestep, so the mover replans round him as today. Gating those out too is
    ///   what froze crowds before (D279): the re-plan is the only answer a stationary man
    ///   leaves. `replan::a_stopped_friend_is_only_walked_through_after_the_replan` and
    ///   `head_on::a_mid_lane_rester_is_answered_by_pause_and_replan` pin exactly this arm;
    /// * a **target-less walk whose goal a blocker holds** keeps Hammer A's seat in the
    ///   avoid list, and the re-plan is the ejection out of that box: gating it would
    ///   freeze an older mover inside contact for the match. So the seat case replans
    ///   regardless of age, exactly as `keep_seat` in `replan_around_bodies` scopes it.
    ///
    /// Multi-blocker: **any** blocker matching the first two arms makes the mover replan
    /// round the whole held list, as today. Only an all-younger, all-give-way crowd lets
    /// the older mover keep his route and stand at contact until they clear.
    fn younger_must_go_round(
        &self,
        id: EntityId,
        blockers: &[(EntityId, crate::ground::Clear)],
    ) -> bool {
        // **A man settled at his work replans as today (conservative fallback).** Exactly
        // two mover shapes are exempt: a gatherer with progress on the task (taking), and
        // a gatherer or builder whose route is spent (standing at his node/site - this
        // arm also covers a farmer between spots carrying a leftover progress fraction
        // toward his next whole unit, whose walk to the next stance is a work walk, not a
        // lane pass). Neither is walking anywhere the gate can protect: his refused step
        // is incidental contact at the place he works, and the re-plan redraw to his
        // stance is the hold that keeps him there
        // (`overlap::a_newcomer_does_not_move_the_working_gatherers` pins the working man
        // never leaving his ground; the movement-pass stand for a taking man handed zero
        // delta is the other half of that hold). A gatherer still walking to the node -
        // progress 0, live route - is **not** exempt: the gate applies to him in full,
        // which is what the TC-lane trio's leaver needs.
        if self
            .find(id)
            .is_some_and(|entity| self.settled_at_work(entity))
        {
            return true;
        }
        for (blocker, _) in blockers {
            if blocker.0 < id.0 || !self.will_give_way(id, *blocker) {
                return true;
            }
        }
        // Hammer A seat exception (see above): a target-less walk aimed at a goal a
        // blocker stands inside replans round him whatever their ages.
        self.goal_inside_blocker_box(id, blockers)
    }

    /// **Whether this target-less walk's goal sits inside a blocker's grown
    /// box** (Hammer A): the one predicate the gate above,
    /// `replan_around_bodies`' `keep_seat` scope and `walk_the_step`'s
    /// `goal_guarded` check share. They must stay identical or the Hammer A
    /// jam returns - the gate must release exactly the walks whose seat the
    /// re-plan keeps in the avoid list - so there is one definition, here,
    /// and all three call it.
    fn goal_inside_blocker_box(
        &self,
        id: EntityId,
        blockers: &[(EntityId, crate::ground::Clear)],
    ) -> bool {
        let target_less = matches!(
            self.find(id).map(|entity| entity.task),
            Some(Task::Move { target: None, .. })
        );
        target_less
            && self.replan_goal(id).is_some_and(|goal| {
                blockers.iter().any(|(_, clear)| {
                    (goal.0.raw() - clear.at.0).abs() <= clear.half.0 + clear.reach
                        && (goal.1.raw() - clear.at.1).abs() <= clear.half.1 + clear.reach
                })
            })
    }

    /// **Whether a blocker will sidestep on his own refused step** (2026-12-17): he has a
    /// walk of his own to execute - a live route (moving, or paused with the route kept:
    /// the pause arm stands him for the drawn ticks and then the route runs), or a spent
    /// route he still walks on from his task aim (`Move`/`Hunt` at their point, a carrier
    /// at his wall point - `decide` hands both a delta every tick). A man settled at work
    /// or standing idle has neither: his route is spent and `decide` hands him nothing, so
    /// nobody will ever move him - the mover must go round.
    ///
    /// **And his walk must actually run into the mover.** A younger man ahead of the mover
    /// walking the same way (a queue leader, a fleeing runner), or beside him converging
    /// on the same bush, never has a step refused *by the mover*, so he never re-plans
    /// round him - waiting for him to sidestep is waiting for ever, and his own stack of
    /// refused ticks then re-tasks him in `decide` (measured:
    /// `gather_standoff_rule::three_gatherers_all_work_the_same_square` under a
    /// route-live-only test). The test is the press floor's own, run for the blocker: his
    /// next landing, one whole step toward his aim, pressed deeper into the mover's box
    /// than where he stands. Only then will his step be refused by the mover, his own
    /// trigger fire (an older blocker exists for him), and the sidestep route be drawn.
    ///
    /// **And he must be getting on with it.** The gate stands the mover at contact, and
    /// contact re-draws the blocker's pause every time it expires (the press scan pauses
    /// the higher id on every touching tick it is drawn), so a genuine sidestep runs at
    /// one step in three ticks (ally) - the mover's own refused count is no measure of
    /// that, and a wait bound on it cuts the sidestep in half (measured on the pair
    /// fixture: 20 ticks). What measures it is the blocker: paused (his pause is running
    /// out) or moved within one pause window (his sidestep is executing). A blocker doing
    /// neither - standing unpaused, unmoved, his re-plans coming back at his own feet -
    /// is not giving way however live his route looks (measured, frozen for 3,000 ticks:
    /// `evasion::a_stale_route_never_stacks_through_the_body_it_meets` under a
    /// route-live-only test). When he stops progressing the mover replans round him on
    /// that very tick, so the gate can never be a hard freeze.
    ///
    /// **Or he is the head of the mover's queue.** An ally ahead of the mover, progressing
    /// toward a goal farther from the mover than he stands, is walked behind, not round:
    /// the follower holds contact and the file drains in order, exactly as today. Only an
    /// ally qualifies - an enemy ahead is a fleeing target and the chase replans round him
    /// as today.
    ///
    /// **Or his route is already the sidestep.** Once the blocker's own trigger has fired
    /// he holds a route drawn after the mover stopped moving (its stamp is at or after
    /// the mover's last step - the past test's own comparison), bending round the mover
    /// to a corner of his box. Executing that bend may run tangential or even away from
    /// the mover's centre for ticks at a time, so the heading test alone would release
    /// the mover back into replanning mid-sidestep - the dance this gate exists to stop.
    /// A progressing blocker whose route was drawn since the mover last moved is already
    /// giving way, whatever his next waypoint is.
    fn will_give_way(&self, mover: EntityId, blocker: EntityId) -> bool {
        let Some(entity) = self.find(blocker) else {
            return false;
        };
        if entity.kind != EntityKind::Unit {
            return false;
        }
        // **A blocker settled at his work never gives way**, the mirror of the
        // mover-side exemption in `younger_must_go_round`: a gatherer with
        // progress on the task (taking), or a gatherer/builder whose route is
        // spent (standing at his node/site). The taking arm is load-bearing
        // because of the stale-tail trap: the zero-delta stand in `move_bodies`
        // keeps the taking man's route points, so `next_waypoint` answers his
        // route's first (leftover head) waypoint, his stamp stays fresh against a
        // mover who stopped at contact, and `progressing` below holds on the pause the mover's
        // own press scan keeps re-arming - the heading/queue/stamp arms then
        // read true for a man who will never move
        // (`head_on::an_older_walker_replans_round_a_taking_gatherer_in_his_lane`).
        // The spent-route arm covers the gatherer/builder decide hands nothing.
        if self.settled_at_work(entity) {
            return false;
        }
        let Some(mover_entity) = self.find(mover) else {
            return false;
        };
        // The move window covers one whole pause-and-move cycle: the longest drawn
        // pause (other player) plus the move tick itself. On the tick a sidestepping
        // man resumes, his pause has just hit zero and his last step is a pause old.
        // The window is bounded and scales with tick rate (pause ms x rate): a false
        // positive here - a blocker wrongly read as progressing - delays the mover's
        // re-plan by at most that window, never freezes him.
        let rate = i64::from(self.tick_rate_hz.max(1));
        // `.max(1)` makes the inner value a positive `i64`, so the `u64`
        // conversion cannot fail; `unwrap_or(1)` is unreachable-but-safe (the
        // old `u64::MAX` fallback would have overflowed in the `+ 1`).
        let window = u64::try_from((crate::PAUSE_OTHER_MS * rate / 1_000).max(1)).unwrap_or(1) + 1;
        let progressing = entity.pause_remaining > 0
            || (self.tick.saturating_sub(window) <= entity.last_moved
                && entity.last_moved != entity.born);
        if !progressing {
            return false;
        }
        let aim = match self.next_waypoint(blocker) {
            Some(point) => point,
            None => match entity.task {
                Task::Move { to, .. } | Task::Hunt { to } => to,
                Task::Return { drop, .. } => {
                    let radius = self.body_radius(entity.unit);
                    self.wall_point(entity.position, drop, radius)
                        .unwrap_or(entity.position)
                }
                _ => return false,
            },
        };
        let (heading_in, queueing) = if aim == entity.position {
            (false, false)
        } else {
            match entity.speed.div_exact(i64::from(self.tick_rate_hz.max(1))) {
                Err(_) => (false, false),
                Ok(step) => {
                    let (dx, dy) = step_towards(entity.position, aim, step.raw());
                    let landing = (entity.position.0.raw() + dx, entity.position.1.raw() + dy);
                    let reach = self.reach_raw(entity.unit, mover_entity.unit);
                    let here_gap = (mover_entity.position.0.raw() - entity.position.0.raw())
                        .abs()
                        .max((mover_entity.position.1.raw() - entity.position.1.raw()).abs());
                    let landing_gap = (mover_entity.position.0.raw() - landing.0)
                        .abs()
                        .max((mover_entity.position.1.raw() - landing.1).abs());
                    // One step of tolerance: at the tick the mover was refused, the blocker's
                    // own landing can sit exactly at the reach (he is a step farther on than
                    // the mover's landing that touched him), and his aim beyond the mover
                    // enters the box anyway.
                    let heading = landing_gap < here_gap
                        && (landing_gap < reach + step.raw().max(0)
                            || crate::segment_enters_open_box(
                                entity.position.0.raw(),
                                entity.position.1.raw(),
                                aim.0.raw(),
                                aim.1.raw(),
                                mover_entity.position.0.raw(),
                                mover_entity.position.1.raw(),
                                reach,
                            ));
                    // **A queue leader is given way to as well**: an ally ahead of the mover,
                    // walking his own walk away from him toward a goal farther off than he
                    // stands (the man at the head of the file to the bush, the carrier in
                    // front of the queue for the drop). The follower queues behind him at
                    // contact instead of re-planning round him every tick - that is today's
                    // queue shape, and the gate must not un-form it. An enemy ahead is a
                    // fleeing target, not a queue: the chase replans round him as today
                    // (`stances::a_defensive_unit_gives_up_a_chase_beyond_its_ground`).
                    let queue = mover_entity.player == entity.player
                        && landing_gap >= here_gap
                        && self.replan_goal(blocker).is_some_and(|goal| {
                            let from_mover = |point: (Fixed, Fixed)| {
                                let dx = i128::from(point.0.raw() - mover_entity.position.0.raw());
                                let dy = i128::from(point.1.raw() - mover_entity.position.1.raw());
                                dx * dx + dy * dy
                            };
                            from_mover(goal) > from_mover(entity.position)
                        });
                    (heading, queue)
                }
            }
        };
        heading_in
            || queueing
            || self
                .paths
                .get(&blocker)
                .is_some_and(|route| route.created >= mover_entity.last_moved)
    }

    /// **Plan the same goal again, round the bodies that refused the step** (D281).
    ///
    /// The goal is the route's own last point, so the re-plan does not drift toward a tile centre. A search that fails leaves the
    /// old route in place and the man stands, which is the original's answer to a wall of bodies he cannot get round, and what the
    /// pause is for.
    ///
    /// **The re-plan takes a FRESH stamp** (D320). `path->createdAt` is the past test's only input, and in the original a re-plan
    /// is a **new path**, so a collider that has not moved since *that* plan is past and is walked through.
    ///
    /// Keeping the old stamp made a stopped man permanently non-past: the walker re-planned on every tick it touched him, got the
    /// same route straight through him, and ended **0 raw** from the man it was passing (measured at tick 176 of
    /// `replan::a_stopped_friend_is_only_walked_through_after_the_replan`), which reads to a player as one villager standing inside
    /// another for ever.
    fn replan_around_bodies(
        &mut self,
        id: EntityId,
        blockers: &[(EntityId, crate::ground::Clear)],
    ) {
        let Some(goal) = self.replan_goal(id) else {
            return;
        };
        // A new path, so a new stamp: a body that has stood still since this moment is past (`path->createdAt >= lastMoveTime`).
        let created = self.tick;
        let mates = self
            .paths
            .get(&id)
            .map(|route| route.mates.clone())
            .unwrap_or_default();
        let Some(from) = self.position(id) else {
            return;
        };
        // **Hammer A (2026-12-07): a target-less walk keeps its goal-seat in the avoid list even when stood
        // inside it.** The solver exits a start-inside body to the nearest corner, and that exit is the
        // ejection the overlap jam needs: without this the re-plan drops the seat, aims straight back at it,
        // and every inward leg is refused, freezing the man inside contact for the match. Scoped to target-less
        // walks whose seat is the route goal itself - unit-target walks, gathers and the rester chain never meet
        // it, so their held behaviour is byte-for-byte what it was.
        let keep_seat = self.goal_inside_blocker_box(id, blockers);
        // **A body already stood inside is not walked around** - only out of. The step that recorded it was taken
        // (the epilogue never writes a position), so the mover is *inside* the grown box: the solver's start-inside
        // exit would step him to the nearest corner, which for a symmetric pass-through is the one he came from -
        // measured, two villagers walking to one bush backed 8,000 raw out and never pressed closer than 0.36 tiles,
        // where the levelled search pressed straight on to 0.23. A stopped body is never stood inside (touching is
        // not inside), so it stays on the avoid list and D281's walk-round still runs; a walker that will have moved
        // by next tick is pressed through, and the pause is what separates the pair.
        let held: Vec<crate::ground::Clear> = blockers
            .iter()
            .copied()
            .map(|(_, clear)| clear)
            .filter(|clear| {
                if keep_seat
                    && (goal.0.raw() - clear.at.0).abs() <= clear.half.0 + clear.reach
                    && (goal.1.raw() - clear.at.1).abs() <= clear.half.1 + clear.reach
                {
                    return true;
                }
                let (fx, fy) = (from.0.raw(), from.1.raw());
                let (gx, gy) = (clear.half.0 + clear.reach, clear.half.1 + clear.reach);
                fx <= clear.at.0 - gx
                    || fx >= clear.at.0 + gx
                    || fy <= clear.at.1 - gy
                    || fy >= clear.at.1 + gy
            })
            .collect();
        if let Ok(points) = self.plan_path_avoiding(Some(id), from, goal, &held) {
            let last = points.last().copied();
            self.put_route(
                id,
                crate::Route {
                    points,
                    created,
                    mates,
                },
            );
            if let Some(last) = last {
                self.note_farm_stance(id, last);
            }
            self.repath_count += 1;
        }
    }

    /// **Re-record a farmer's stance from a re-plan's certified end** (ADR 0035 invariant 4):
    /// the stance is wherever the newest route to the current spot actually ends, so a man
    /// refused at the old stance (a stander moved onto it) settles at the new closest point
    /// instead of walking at the occupied one for ever. A non-farm gather's stance is inert
    /// and never written.
    fn note_farm_stance(&mut self, id: EntityId, stance: (Fixed, Fixed)) {
        let node = match self.find(id).map(|entity| entity.task) {
            Some(Task::Gather { node, .. }) => node,
            _ => return,
        };
        if !self
            .find(node)
            .is_some_and(|entity| self.is_farm_role(entity))
        {
            return;
        }
        // The certified end as it stands, outside the plot or not: the take
        // gate in `decide` bounds taking to the plot, so a re-plan that ends
        // beside a walled ring settles him there instead of aiming him at an
        // unreachable diagram point inside it for ever.
        if let Some(entity) = self.find_mut(id)
            && let Task::Gather { stance: slot, .. } = &mut entity.task
        {
            *slot = stance;
        }
    }

    /// **The point a re-plan aims at**: the route's last waypoint, or - when the route is spent - the point the task is still
    /// walking to.
    ///
    /// A body with no waypoints is not a body with no goal. `move_bodies` walks a `Task::Move` whose route is empty along the
    /// task layer's own direction, one whole step a tick, so a spent route still drives a man at his `to`; a re-plan that bailed
    /// on the empty route therefore left him walking straight through friends with nothing to steer round. Measured on
    /// `contact_needs_one_collision`: two men sent at one target from the same side ended **0 raw** apart, and every tick of
    /// the approach recorded the friend as a blocker with **0 re-plans**.
    fn replan_goal(&self, id: EntityId) -> Option<(Fixed, Fixed)> {
        if let Some(point) = self
            .paths
            .get(&id)
            .and_then(|route| route.points.last().copied())
        {
            return Some(point);
        }
        // Only the tasks that walk on a point of their own need this: `Gather` and `Build` have no `to`, and
        // when their route is spent they do not walk either (`motion_of` answers `next_waypoint` alone, so a spent route is
        // no delta and the body stands), which leaves nothing for a re-plan to steer. A carrier walks at his wall
        // point with no route at all, so a wall in his lane - a castle the test placed after the order, a farm
        // the game grew around him - holds him for the rest of the match: measured, a loaded woodcutter pressed
        // a castle footprint for 400,000 ticks with the bank stuck at 100 of 400. His goal is the nearest point
        // on the footprint grown by his own radius (0029), and the arm walks the wall, not the anchor, so a
        // route that leads beside it is a route he can finish.
        //
        // **A spent gather walks at his node, a spent builder at his site** (ADR 0026, U38-A try 3: one walk).
        // Try 2's spent-push refusal strands a stood queue when the route is gone: the stand is recorded but the
        // re-plan above bails for want of a goal, so the man never walks round - measured, three gatherers worked
        // 4 of 1200 ticks, the third standing one step short of the bush for the match. The order-time plan aims
        // at the same point, so this only re-draws the leg the queue stands on. Where no room exists the search
        // fails, the old route stays, and the man stands (the corridor, the 0024 wait) - never through.
        match self.find(id)?.task {
            // **A spent farm gather still has a goal** (ADR 0035 invariant 4): its recorded
            // stance, or the diagram spot when no stance was recorded yet. Without this a
            // spent route bailed here and a man refused at a tree-covered spot stood for
            // the match — measured, a plot never emptied and no reseed ever fired.
            Task::Gather { stance, .. } if stance != (Fixed::ZERO, Fixed::ZERO) => Some(stance),
            Task::Gather { node, spot, .. }
                if self
                    .find(node)
                    .is_some_and(|entity| self.is_farm_role(entity)) =>
            {
                self.farm_spot_point(node, spot)
            }
            Task::Move { to, .. } | Task::Hunt { to } => Some(to),
            Task::Return { drop, .. } => {
                let here = self.position(id)?;
                let radius = self.body_radius(self.find(id).and_then(|entity| entity.unit));
                self.wall_point(here, drop, radius)
            }
            _ => None,
        }
    }

    /// **The order is done**: the body is idle where it stands and its route goes with the order.
    fn end_walk(&mut self, id: EntityId) {
        if let Some(entity) = self.find_mut(id) {
            entity.task = Task::Idle;
        }
        self.paths.remove(&id);
        self.stalled.remove(&id);
    }

    /// Drop the waypoint the body is standing on.
    fn spend_waypoint(&mut self, id: EntityId) {
        if let Some(route) = self.paths.get_mut(&id)
            && !route.points.is_empty()
        {
            route.points.remove(0);
        }
    }

    /// **The refusals**, in the original's order. `Some(decision)` means the step is not taken.
    fn refusal(
        &self,
        id: EntityId,
        here: (Fixed, Fixed),
        landing: (Fixed, Fixed),
        pauses: &mut Vec<(EntityId, EntityId)>,
        blockers: &mut Vec<(EntityId, crate::ground::Clear)>,
    ) -> Option<StepDecision> {
        let entity = self.find(id)?;
        // **Only a unit is stopped by anything.** An arrow is an entity that moves through the same pass, and it flies over
        // the field - a shot whose last step lands on the building it was fired at must not be refused by the ground under
        // it. A building does not walk either.
        if entity.kind != EntityKind::Unit {
            return None;
        }
        let own = self.body_radius(entity.unit);
        let target = Self::order_target(entity);
        // A walk at a building touches its pillow - face or rounded corner - not its grown boxes, so
        // rounding a box corner is a graze and only the disc-tangent kiss arrives. The kiss stays
        // Move-scoped (0029 evaluation 2026-12-11, as above). Every other task and target keeps the box test.
        let pillow = matches!(entity.task, Task::Move { .. })
            && target.is_some_and(|thing| {
                thing != id
                    && self
                        .find(thing)
                        .is_some_and(|thing| thing.kind == EntityKind::Building)
            });
        // **Who else the landing touches.** Scanned once, before the refusals below, so the target rule and the
        // goal rule read the same list the body loop would record: any live unit overlapping the landing, except the
        // mover himself and his moving mates (the path-ignore list). A body that has not moved since the route was
        // planned counts here even though the body loop walks past it: the route cannot account for a body standing
        // on the contact point or the goal itself, and skipping it would walk the mover into his friend.
        // Nothing is recorded here; a refusal records its own crowd for the replan below, so a mere touch
        // does not buy a search.
        let touches_target = target.is_some_and(|thing| {
            thing != id
                && (if pillow {
                    self.pillow_touch(thing, landing, own)
                } else {
                    self.body_touches(thing, landing, own)
                })
        });
        // Only a walk that names another *unit* as its target reads the collision list this way. Gatherers,
        // builders and crowds pile onto their node, site or tile by design - holding every one of them at arm's
        // length the moment a friend touches the same spot would un-jam every crowd in the game - while a walk
        // that names a fellow body must stop at contact instead of stacking onto him.
        let unit_target = matches!(target, Some(thing) if thing != id && self.find(thing).is_some_and(|entity| entity.kind == EntityKind::Unit));
        // **No spent-push exception** (U39): a push with no route left used to press through a stopped body past the
        // arrival's doorstep (a tile and a half round the goal), because a routed walk's bend was gone and the queue
        // behind it starved. The no-jump rule retires the distinction: a spent push is refused like a routed walk, and
        // the queue it stood in is answered by the seat, the wait and the retarget - which own the doorstep either way.
        // **Hammer A (2026-12-07): a target-less walk still stops at contact** - with a body holding its own
        // route goal. Mid-route the walk presses through and re-plans exactly as before (the rester chain, the
        // corridor exception); only a landing that overlaps a goal-sitter is refused, so a crowd ordered onto one
        // tile jams at contact instead of stacking on the point.
        let target_less = matches!(entity.task, Task::Move { target: None, .. });
        let on_goal = unit_target && self.replan_goal(id).is_some_and(|goal| goal == landing);
        // A push has no route left, so nothing was planned around whoever stands ahead of it: every push
        // landing is scanned, while a routed walk only pays for the scan when the landing touches its target
        // or ends the walk. Mates are walked over, not scanned: a group ordered together jams instead of holding
        // at arm's length, and only a non-mate on the contact point or the goal means re-path, not arrival.
        let pushing = self
            .paths
            .get(&id)
            .is_none_or(|route| route.points.is_empty());
        let finishing = self
            .paths
            .get(&id)
            .is_some_and(|route| route.points.len() == 1);
        // Who else the landing touches, scanned once so the target rule and the goal rule below read the
        // same list: any live unit meeting the landing (touching counts, U36 ruled 2026-11-30), except the mover
        // himself and his moving mates (the path-ignore list). A body that has not moved since the route was
        // planned counts here even though the body loop walks past it: the route cannot account for a body standing
        // on the contact point or the goal itself, and skipping it would walk the mover into his friend. Nothing
        // is recorded here; a refusal records its own crowd for the replan, so a mere touch does not buy a search
        // unless the walk names a body (then it joins the avoid list below).
        let mut crowded: Vec<EntityId> = Vec::new();
        if touches_target || pushing || finishing || target_less {
            for other in self.entities.iter().filter(|other| {
                other.kind == EntityKind::Unit && other.id != id && Some(other.id) != target
            }) {
                let reach = self.reach_raw(entity.unit, other.unit);
                if (other.position.0.raw() - landing.0.raw()).abs() > reach
                    || (other.position.1.raw() - landing.1.raw()).abs() > reach
                {
                    continue;
                }
                let moving = self
                    .paths
                    .get(&other.id)
                    .is_some_and(|route| !route.points.is_empty())
                    && other.pause_remaining == 0;
                if moving && self.is_mate(id, other.id) {
                    continue;
                }
                if !crowded.contains(&other.id) {
                    crowded.push(other.id);
                }
                // **The approach is planned round, not just refused at - but only for a walk that names a
                // body.** The scan runs on the walk's tail (touching, pushing, finishing), and every body it finds
                // joins the avoid list, so the replan below steers round the stander instead of walking onto him -
                // which is what puts the second man *beside* his friend rather than inside him. A crowd ordered onto
                // a tile, or gatherers onto a node, press by design: recording their neighbours would replan every
                // tail tick and hold the crowd at arm's length instead of letting it jam.
                if unit_target {
                    let half = match self.body_radius(other.unit) {
                        0 => self.scale / 2,
                        own_other => own_other,
                    };
                    if !blockers.iter().any(|(existing, _)| *existing == other.id) {
                        blockers.push((
                            other.id,
                            crate::ground::Clear {
                                at: (other.position.0.raw(), other.position.1.raw()),
                                half: (half, half),
                                reach: own,
                            },
                        ));
                    }
                }
            }
        }
        // 1. **A collision with the order's own target ends the order** (`0x127d`, *"That collision is with our target, so
        //    we're done"*). The test is the game's own: the mover's box against the thing's box (`FUN_00840830`), grown by its
        //    radius. A walk that names a house therefore stops with its body against the wall, and one that names a man stops
        //    at his shoulder - the same distance for both of the owner's clicks.
        //
        // **...but only when the target is all it touches** (contact_needs_one_collision): the binary's arrival arm is gated
        // on the whole collision list - a count beside the target, or an entry that is not the target, re-paths (`0x128b`)
        // instead. A friend standing on the contact point, or on the walk's own goal, means re-path, not arrival: the step
        // is refused (`WaitBlocked`, so the stalled count and the replan both run) and nothing ends the order. Only for
        // walks that name another *unit*: gatherers, builders and crowds pile onto their node, site or tile by design,
        // and holding every one of them at arm's length the moment a friend touches the same spot would un-jam every
        // crowd in the game and stall every node.
        if touches_target && !crowded.is_empty() && unit_target {
            Self::record_crowd(self, &crowded, own, blockers);
            return Some(StepDecision::WaitBlocked);
        }
        if touches_target {
            // **A carrier does not stop a step short of the fence** (0029). His arrival is the bank, not the
            // touch: a landing that only touches the drop building is taken, the cut owns the contact on the
            // way in, and the deposit owns the arrival. Standing on the touch instead strands him a step short
            // with a full load - measured, a carrier at **4,741 raw** off a **4,000** fence for the match.
            // Return-scoped: Move still ends its walk on the touch, and every other task stops where its own
            // arrival rule already stops it.
            let home = matches!(entity.task, Task::Return { .. })
                && target.is_some_and(|thing| {
                    thing != id
                        && self
                            .find(thing)
                            .is_some_and(|thing| thing.kind == EntityKind::Building)
                });
            // **A farmer gathering a farm does not stop at its touch either** (ADR 0035
            // invariant 4): the cut above is skipped for him, and this refusal would only
            // re-impose the stand the cut was skipped to avoid — measured standing at a
            // forest-overlapped plot's grown corner for the rest of the match. The tiles
            // under the plot that block are other things' boxes (trees), and the ground
            // clause below refuses entering them and buys the re-plan.
            let farm_gather = matches!(entity.task, Task::Gather { .. })
                && target.is_some_and(|thing| {
                    thing != id
                        && self
                            .find(thing)
                            .is_some_and(|thing| self.is_farm_role(thing))
                });
            if !home && !farm_gather {
                return Some(StepDecision::WaitTarget);
            }
        }
        // 2. **The ground.** Impassable terrain is the game's **point test** (`FUN_008aa480` - a tile, no radius), which is
        //    what `tile_walkable` answers. The *things* on the ground are **boxes**, and the mover's box may not enter them
        //    (`FUN_00840830` grows the query box by its radius): that is the half a centre-on-the-border walk was missing,
        //    and it is the same ruler the plan uses, so a route the plan handed over is a route the step accepts.
        // **A world with no map knows no blocked ground** - a bare `World::new` (a unit test of the mover, a fixture that
        // only wants collision) must still be able to walk.
        let (tx, ty) = self.tile_of_raw(landing);
        let on_map = (u16::try_from(tx), u16::try_from(ty));
        let walkable =
            self.ground.is_none() || matches!(on_map, (Ok(x), Ok(y)) if self.tile_walkable(x, y));
        if !walkable {
            return Some(StepDecision::WaitGround);
        }
        // **And the objects' boxes, by the game's own test**: `FUN_00840830` grows the query box by the mover's radius and
        // collides on `<=`, so a landing that *touches* a tree, a wall or a footprint is refused - not only one that
        // penetrates it. Two clauses, because the game never has a body inside an object (its placement phase prevents it)
        // while ours can start that way, and a plain yes/no would nail such a body to the spot:
        //
        // 1. a landing that touches an object tile the body does **not** already touch is refused;
        // 2. a landing that takes the body **deeper** into one it does touch is refused too, so it may slide out but not in.
        // **The ruling is in, and the step does not follow it yet** (`docs/archive/research/parity-plan.md` P3, D330): the binary's test collides on
        // **touching** (`FUN_00840830`, four `<=`), while this clause refuses only a landing that *penetrates* a new object. D306 settled
        // the apparent contradiction - the owner measured a packed trebuchet threading a one-tile hole, so touching-as-collision and a
        // passable one-tile gap are both true - which means the box this test grows is **not** the body's nominal radius: a body whose
        // radius is half a tile still has to fit a lane one tile wide. P3 therefore lands with the plan/step agreement, and the
        // one-tile-gap fixture has to stay green through it.
        if let Some(ground) = self.ground.as_ref() {
            // The kiss stays Move-scoped (0029 evaluation 2026-12-11): the target building's own tiles read
            // through the pillow - the outer corner squares are walkable advance, not penetration - while
            // every other object keeps the box test, so a tree beside the house still refuses. Either ruler
            // going deeper refuses the step.
            let skip: Vec<(u16, u16)> = if pillow {
                target
                    .and_then(|thing| self.find(thing))
                    .map(|thing| self.footprint_area(thing))
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            let landing_depth = ground
                .object_depth_skipping(self.scale, (landing.0.raw(), landing.1.raw()), own, &skip)
                .max(if pillow {
                    target.map_or(0, |thing| self.pillow_depth(thing, landing, own))
                } else {
                    0
                });
            if landing_depth > 0 {
                let here_depth = ground
                    .object_depth_skipping(self.scale, (here.0.raw(), here.1.raw()), own, &skip)
                    .max(if pillow {
                        target.map_or(0, |thing| self.pillow_depth(thing, here, own))
                    } else {
                        0
                    });
                if landing_depth > here_depth {
                    return Some(StepDecision::WaitGround);
                }
            }
        }
        // **No press is taken deeper** (owner 2026-12-07: stop at contact, the younger walks
        // round, the older continues). A landing that overlaps a live body the mover is not
        // ignoring is refused only when it presses *deeper* than where the step started - holding
        // contact or sliding out stays a taken step, so parallel walkers keep walking and a man
        // already inside walks out instead of freezing. The pause below still picks the older to
        // continue (higher id stands) and the re-plan steers the younger round; where no room
        // exists the re-plan keeps the old route and the past rule walks the winner through the
        // paused loser (the corridor exception, D210).
        let mut pressed = false;
        for other in self
            .entities
            .iter()
            .filter(|other| other.kind == EntityKind::Unit && other.id != id)
        {
            let reach = self.reach_raw(entity.unit, other.unit);
            let (dx, dy) = (
                other.position.0.raw() - landing.0.raw(),
                other.position.1.raw() - landing.1.raw(),
            );
            // **A box, not a disc** (P16, D339): the binary's query is four `<=` on the two bodies' grown axis-aligned boxes
            // (`FUN_00840830`: the mover's `max_x + inset` against the candidate's own box at `+0x20 + idx*4`), and the talk
            // says the unit is shrunk to a point and everything else grown - a box. `reach` is the two halves summed, so one
            // comparison per axis is the same test. A disc is strictly smaller than the box of the same half-extent, so the
            // disc took landings the original counts as collisions: measured over an acceptance match, **4,741 of 218,920**
            // body-steps (2.17%) sat in the difference (`collision_probe`). Touching collides (U36 ruled 2026-11-30,
            // inclusive `<=` per HD's `FUN_00840830` and DE's inclusive tile visit): only the `+0x268` inset stays
            // P3's slice (blocked on the matching binary).
            if dx.abs() > reach || dy.abs() > reach {
                continue;
            }
            // **The path-ignore list** (`0x1242`, *"That's a path ignore unit"*): the mover's own group, and only while
            // its members are **moving** - the binary builds that list from the route's objects whose `isMoving`
            // (`+0x2a0`) answers 1 or whose `+0x150` answers 1, and a stopped unit's velocity is zero. So a stopped mate
            // is not ignored: he blocks, which is what "units give up their formation when the stop button is pressed" means.
            let moving = self
                .paths
                .get(&other.id)
                .is_some_and(|route| !route.points.is_empty())
                && other.pause_remaining == 0;
            if moving && self.is_mate(id, other.id) {
                continue;
            }
            // 3. **No step crosses a standing body, not even a past one** (U39). A collider that has not moved since
            // this route was planned used to be dropped here - the past rule walked the winner through the paused loser
            // after a fresh-stamp re-plan. The game's own arrival answers a meeting with a seat beside the node, never
            // with a step through a standing body, so the past test keeps its stamp and its diagnostics and loses its
            // step: a stopped collider is refused like any other standing body, and the answer is the re-plan round it.
            // The segment itself is tested, not only the landing: a walk's step is shorter than any body's box,
            // so the landing test already sees what this arm names, and this is the pin that keeps it true. A start strictly inside is a walk-out, not a crossing; touching the
            // face mid-segment is contact, not entry. The only bodies a step crosses are moving mates (the formation
            // walk-over, dropped from the scan above).
            if !moving {
                let from_outside = (here.0.raw() - other.position.0.raw()).abs() >= reach
                    || (here.1.raw() - other.position.1.raw()).abs() >= reach;
                if from_outside
                    && crate::segment_enters_open_box(
                        here.0.raw(),
                        here.1.raw(),
                        landing.0.raw(),
                        landing.1.raw(),
                        other.position.0.raw(),
                        other.position.1.raw(),
                        reach,
                    )
                {
                    pressed = true;
                }
            }
            // **A body that has stopped is not a ghost** (D281). D279 read its silence as an exemption - a paused man or one
            // with no route left was walked through - and that made every stopped man pass-through-able, which is the
            // opposite of the original: its path-ignore list is the mover's *moving* mates, so a stopped unit **blocks**.
            // What answers the collision is the re-plan below (the collider's box joins the avoid list); the pause is what
            // stops the pair colliding again while the route is re-made.
            // **The clearance, not the tile** (D282), and it is a **box** (D286): the other body's own radius, grown by the
            // mover's. A tile list could not express 0.4 of a tile and the route cut the corner.
            let half = match self.body_radius(other.unit) {
                0 => self.scale / 2,
                own_other => own_other,
            };
            if !blockers.iter().any(|(existing, _)| *existing == other.id) {
                blockers.push((
                    other.id,
                    crate::ground::Clear {
                        at: (other.position.0.raw(), other.position.1.raw()),
                        half: (half, half),
                        reach: own,
                    },
                ));
            }
            // 4. **The higher id is told to pause** (`cmp eax,esi / jle`, `0x8a80ff`; `setPause(0.25-1.50 s)` at
            //    `0x8a8141`). Nothing else stops the mover: the original's epilogue **never writes a position**, so the
            //    step is taken and the radius retraction it computes is discarded (`0x8a7fe7`). D279 added a second brake
            //    here - *"the older unit wins and walks on, the younger stands"*, `blocked = true` - which the binary does
            //    not have. In a crowd every man stood for every lower-id neighbour and nobody drained: confirmed by the
            //    owner on the test branch (*"villagers get stuck"*) and by the acceptance crew stopping at **7 then 7**.
            // **A pause that is running is not re-armed** - and the one written *this* tick is still only in `pauses` while the
            // pass runs, so both have to be checked. Without the guard the mover re-arms his friend's pause on every refused
            // tick and the loser of a head-on never resumes: measured before it, **1876 ticks (93.8 s)** against the original's
            // 0.25-1.50 s.
            if other.id.0 > id.0
                && other.pause_remaining == 0
                && !pauses.iter().any(|(loser, _)| *loser == other.id)
            {
                pauses.push((other.id, id));
            }
            // Refuse only the press *deeper* - and only *inside* contact: the box gap at the landing against
            // the gap where the step started. Holding contact, sliding out, and stepping *onto* the face stay taken,
            // so parallel walkers keep walking, a man already inside walks out instead of freezing, and a walk ends
            // *at* contact instead of a step short of it - which is what lets a meeting touch, a queue form face to
            // face, and the arrival seat fire for the man behind (owner 2026-12-07: stop *at* contact).
            let here_gap = (other.position.0.raw() - here.0.raw())
                .abs()
                .max((other.position.1.raw() - here.1.raw()).abs());
            let landing_gap = dx.abs().max(dy.abs());
            if landing_gap < here_gap && landing_gap < reach {
                pressed = true;
            }
        }
        // A press refused is a stand, not a shorter step: the re-plan above steers the younger round
        // and the pause lets the older continue. Gatherers have no re-plan goal, so they hold contact
        // and retry (the 0024 wait shape); the arrival seat still disentangles men at the node itself.
        if pressed {
            return Some(StepDecision::WaitBlocked);
        }
        // **A plain target-less walk never steps strictly inside a body it is not arriving on.**
        // It stands and re-plans round it instead of pressing through: the step
        // taken inside is what the re-plan cannot get round (the held filter only
        // walks *out* of a box), and no step crosses a standing body (U39), so a
        // penetration is refused outright and the re-plan bends round from outside.
        // A push with no route left stands like a routed walk - a crowd ordered
        // onto one tile jams at contact instead of stacking on the point - and a
        // landing on the walk's own goal is the arrival rules' business: a body
        // holding the goal is waited beside, not refused here. Touching the grown
        // face still presses, so the solver's certified graze and the pause chain
        // are untouched. Work walks (gather, build, return, hunt) and walks that
        // name a fellow body keep their own chains above: the press loop refuses
        // the deeper press for every task, and the target/crowd arms steer
        // attackers beside their friend. This arm is the plain walk's.
        // **No room is no deadlock.** Where no route round exists - a one-tile
        // corridor - the re-plan comes back straight and the pair slides past
        // each other face to face (measured: closest 8000 raw, never strictly
        // inside), the pause still drawn on the touching ticks. Standing until a
        // bend exists would be the lane deadlock D320's note measured; pressing
        // after one stand would re-open the spiral, so the arm holds every time.
        //
        // **ADR 0026 note (2026-12-09, re-landed U38-A), narrowed by U39 (2026-12-10): unifying this arm to
        // every task was tried three ways and reverted, then re-landed behind the ruled 0024 wait/retarget
        // production slice. The past-independent, push-covering scan held the corridor work-walk grind (watched RED
        // to GREEN: dead centre at tick 204), but stranded every work arrival that converges through a squeeze. U39
        // retires the walk-through half of that bargain: no step crosses a standing body, past or not, spent or
        // routed - the guard above refuses the segment, and the corridor answers with pause and re-plan, never
        // through. The seat, the wait and the retarget still own every doorstep.
        let plain_walk = matches!(
            self.find(id).map(|entity| &entity.task),
            Some(Task::Move { target: None, .. })
        );
        if !blockers.is_empty()
            && plain_walk
            && !unit_target
            && self
                .paths
                .get(&id)
                .is_some_and(|route| !route.points.is_empty())
        {
            let goal_guarded = self.goal_inside_blocker_box(id, blockers);
            if !goal_guarded {
                let penetrating = blockers.iter().any(|(_, clear)| {
                    let gx = clear.half.0 + clear.reach;
                    let gy = clear.half.1 + clear.reach;
                    (landing.0.raw() - clear.at.0).abs() < gx
                        && (landing.1.raw() - clear.at.1).abs() < gy
                });
                if penetrating {
                    return Some(StepDecision::WaitBlocked);
                }
            }
        }
        // A landing that *is* the walk's current goal and overlaps another live body is refused, even when the
        // target rule above did not fire: the step would finish the walk on top of him. Ground and objects win
        // ties (checked above); a crowd on the goal re-plans round it instead of stacking on it.
        //
        // **Hammer A (2026-12-07): the same refusal for a target-less walk ordered onto a tile.** The crowded
        // scan above counts a goal-sitter even when the body loop walks past him (the route cannot account for a
        // body standing on the goal itself), so the trigger is past-independent like the unit-target arrival it
        // extends: only a seat-holder counts, measured by the pair's own reach (`reach_between`, never a
        // constant), touching counts. A rester mid-lane is never on the walker's goal, so the mid-route
        // walk-through, pause and re-plan chain - and the corridor stand-and-retry when no room - are untouched.
        // The blocked bodies are recorded in the replan's shape (the other's half-extent grown by the mover), so
        // the existing `replan_around_bodies` steers round them and the younger walks around; where the search
        // finds no room the old route stays and the man stands and retries.
        // The crowded bodies holding this walk's own route goal, by the pair's own reach (`reach_between`,
        // never a constant), touching counts. Past-independent like the unit-target arrival above: the route
        // cannot account for a body standing on the goal itself, and skipping him would walk the mover into
        // his friend. Empty for every walk that is not a target-less `Move`.
        let seat_holders: Vec<EntityId> = if target_less {
            match self.replan_goal(id) {
                Some(goal) => crowded
                    .iter()
                    .copied()
                    .filter(|other| {
                        let reach = self.reach_between(id, *other).raw();
                        self.find(*other).is_some_and(|friend| {
                            (friend.position.0.raw() - goal.0.raw()).abs() <= reach
                                && (friend.position.1.raw() - goal.1.raw()).abs() <= reach
                        })
                    })
                    .collect(),
                None => Vec::new(),
            }
        } else {
            Vec::new()
        };
        if (on_goal || !seat_holders.is_empty())
            && !crowded.is_empty()
            && (unit_target || target_less)
        {
            // **Ejection, not imprisonment (Hammer A):** a mover already inside a seat-holder's box walks OUT.
            // Inward legs are still refused, so the man cannot press deeper; outward-or-tangential legs are
            // taken, so an early walk-through that predates the seat cannot freeze him inside contact for the
            // match - he leaves by the exit the seat-keeping re-plan drew, then holds at contact from outside.
            // Exiting is measured by the same box gap as the refusal (max axis, `>=` keeps tangential exiting):
            // a Euclidean compare can grow while the box gap shrinks. Seat-scoped only: every other walk answers
            // exactly as before.
            let exiting = target_less
                && !seat_holders.is_empty()
                && seat_holders.iter().all(|other| {
                    let (sx, sy) = self.find(*other).map_or((0, 0), |friend| {
                        (friend.position.0.raw(), friend.position.1.raw())
                    });
                    let here_gap = (here.0.raw() - sx).abs().max((here.1.raw() - sy).abs());
                    let landing_gap = (landing.0.raw() - sx)
                        .abs()
                        .max((landing.1.raw() - sy).abs());
                    landing_gap >= here_gap
                });
            if !exiting {
                Self::record_crowd(self, &crowded, own, blockers);
                return Some(StepDecision::WaitBlocked);
            }
        }
        // A push that would step onto another body is refused for the same reason, when the walk names its
        // target: with no route left the walk is heading straight at its order's goal, and pressing through a
        // stander to get there stacks the mover onto him. A routed walk still presses through and re-plans -
        // crowds would otherwise stop dead on first touch - and a target-less push keeps pressing too, which is
        // how a crowd ordered onto one tile jams instead of holding at arm's length. Moving mates are still
        // walked over (skipped in the scan above).
        if !blockers.is_empty()
            && matches!(
                self.find(id).map(|entity| entity.task),
                Some(Task::Move {
                    target: Some(_),
                    ..
                })
            )
            && unit_target
            && self
                .paths
                .get(&id)
                .is_none_or(|route| route.points.is_empty())
        {
            Self::record_crowd(self, &crowded, own, blockers);
            return Some(StepDecision::WaitBlocked);
        }
        None
    }

    /// The entity an order is trying to reach, when the order has one. **A walk has one now** (D286): the object the click
    /// landed on, if it landed on anything - which is what lets the original's *"That collision is with our target, so we're
    /// done"* arm fire for a move at all.
    /// Record a crowded landing's bodies for the replan, in the body loop's shape: the other's own
    /// half-extent, grown by the mover. Called only on a refused step, so a mere touch never buys a search.
    fn record_crowd(
        &self,
        crowded: &[EntityId],
        own: i64,
        blockers: &mut Vec<(EntityId, crate::ground::Clear)>,
    ) {
        for other in crowded {
            let Some(friend) = self.find(*other) else {
                continue;
            };
            let half = match self.body_radius(friend.unit) {
                0 => self.scale / 2,
                own_other => own_other,
            };
            // Dedupe on the id, not the point: two bodies can share one raw
            // point, and a point-dropped id never reaches the age test.
            if !blockers.iter().any(|(existing, _)| *existing == *other) {
                blockers.push((
                    *other,
                    crate::ground::Clear {
                        at: (friend.position.0.raw(), friend.position.1.raw()),
                        half: (half, half),
                        reach: own,
                    },
                ));
            }
        }
    }

    fn order_target(entity: &Entity) -> Option<EntityId> {
        match entity.task {
            Task::Attack { target, .. } => Some(target),
            // For Gather, order_target IS the task node — there is no second gate point.
            Task::Gather { node, .. } => Some(node),
            Task::Return { drop, .. } => Some(drop),
            Task::Build { site } => Some(site),
            Task::Move { target, .. } => target,
            _ => None,
        }
    }
}

#[cfg(test)]
mod pause_freeze_tests {
    use super::*;
    use std::path::PathBuf;

    use crate::{Command, EntityId, EntityKind};

    const MAP: &str = r#"
schema = 1
[map]
width = 20
height = 14
terrain = [
  "GGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGG",
  "GGGGGGGGGGGGGGGGGGGG",
]
[[map.town_center]]
player = 1
x = 9
y = 7
[[map.town_center]]
player = 2
x = 1
y = 12
"#;

    fn repo(rel: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(rel)
    }

    fn world_of() -> Option<World> {
        let units_file = repo("config/gamedata/units.toml");
        if !units_file.exists() {
            eprintln!("SKIP: gamedata absent");
            return None;
        }
        let resources = ruage_data::load_resources_file(&repo("config/resources.toml"))
            .expect("resources loads");
        let settings = ruage_data::load_sim_file(&repo("config/sim.toml")).expect("sim loads");
        let map =
            ruage_data::load_map_str(MAP, "pause-freeze.toml", &resources).expect("map loads");
        let economy =
            ruage_data::load_economy_file(&repo("config/economy.toml")).expect("economy loads");
        let units = ruage_data::load_units_file(&units_file).expect("units load");
        let mut world = World::new(&settings, 7).expect("a world");
        world.seed_from(&map, &economy, &units).expect("seeding");
        world.load_resources(&resources).expect("resources load");
        Some(world)
    }

    fn spawn_villager(world: &mut World, id: EntityId, x: u16, y: u16) {
        let unit = world.start_villager_unit().expect("a villager role");
        let scale = world.scale();
        world
            .submit_checked(Command::Spawn {
                id,
                player: 1,
                kind: EntityKind::Unit,
                unit: Some(unit),
                position: (
                    Fixed::from_raw(i64::from(x) * scale + scale / 2),
                    Fixed::from_raw(i64::from(y) * scale + scale / 2),
                ),
                speed: Fixed::from_raw(scale / 2),
                hp: 25,
                amount: 0,
            })
            .expect("a villager can be placed");
    }

    fn index_of(world: &World, id: EntityId) -> usize {
        world
            .entities
            .iter()
            .position(|entity| entity.id == id)
            .expect("the body exists")
    }

    /// Seed 7 tick 1646→1650: a paused body whose task layer hands a zero delta
    /// must still tick its pause down, not freeze as `Idle` with pause stuck at 2.
    #[test]
    fn paused_zero_delta_ticks_down() {
        let Some(mut world) = world_of() else { return };
        let id = EntityId(9_900);
        spawn_villager(&mut world, id, 5, 5);
        world.step().expect("the spawn lands");
        let index = index_of(&world, id);
        world.entities[index].pause_remaining = 2;
        world.trace_steps();
        world
            .move_bodies(vec![(index, id, Fixed::ZERO, Fixed::ZERO)])
            .expect("the pass runs");
        assert_eq!(
            world.entities[index].pause_remaining, 1,
            "MEASURED a paused body handed a zero delta kept pause at 2: the Idle bypass froze the timer (seed 7 tick 1650)"
        );
        assert_eq!(
            world.entities[index].last_step,
            StepDecision::Paused,
            "a paused stand is Paused, not Idle"
        );
    }

    /// The underfoot waypoint half of the same jam: a zero delta with the route's
    /// next waypoint underfoot must spend it and walk on, not sit `Idle` with `path=1` forever.
    #[test]
    fn underfoot_waypoint_is_spent_on_zero_delta() {
        let Some(mut world) = world_of() else { return };
        let id = EntityId(9_901);
        spawn_villager(&mut world, id, 5, 5);
        world.step().expect("the spawn lands");
        let index = index_of(&world, id);
        let here = world.entities[index].position;
        let scale = world.scale();
        let onward = (Fixed::from_raw(here.0.raw() + scale), here.1);
        world.paths.insert(
            id,
            crate::Route {
                points: vec![here, onward],
                created: world.tick,
                mates: Default::default(),
            },
        );
        world
            .move_bodies(vec![(index, id, Fixed::ZERO, Fixed::ZERO)])
            .expect("the pass runs");
        assert!(
            !world
                .paths
                .get(&id)
                .is_some_and(|route| route.points.first() == Some(&here)),
            "MEASURED the underfoot waypoint was never spent: zero delta bypassed walk_the_step, path stuck at 1"
        );
    }

    /// **Two bodies on the exact same raw point both reach the replan's age
    /// test** (post-landing OCR on the younger-gives-way slice, 2026-12-17).
    /// `record_crowd` deduped on `clear.at` alone, so the second body stacked
    /// on the first man's point (a state this engine reaches on purpose) was
    /// dropped and his id never reached `younger_must_go_round`, which reads
    /// ages off `blocker.0` - the mover could misread himself as the older of
    /// the pair. Ids are unique, so the dedupe key is the id.
    #[test]
    fn record_crowd_keeps_both_bodies_on_the_same_raw_point() {
        let Some(mut world) = world_of() else { return };
        let a = EntityId(9_902);
        let b = EntityId(9_903);
        spawn_villager(&mut world, a, 5, 5);
        spawn_villager(&mut world, b, 5, 5);
        world.step().expect("the spawns land");
        // Stack b on a's exact raw point (the settle pass nudges a spawned
        // overlap apart; a pressed crowd reaches this point on its own).
        let at = world.position(a).expect("a stands");
        let index_b = index_of(&world, b);
        world.entities[index_b].position = at;
        let (pa, pb) = (
            world.position(a).expect("a stands"),
            world.position(b).expect("b stands"),
        );
        assert_eq!(
            (pa.0.raw(), pa.1.raw()),
            (pb.0.raw(), pb.1.raw()),
            "PRECONDITION: the two bodies are not on the same raw point: {:?} vs {:?}",
            (pa.0.raw(), pa.1.raw()),
            (pb.0.raw(), pb.1.raw())
        );
        let mut blockers: Vec<(EntityId, crate::ground::Clear)> = Vec::new();
        world.record_crowd(&[a, b], world.scale() / 5, &mut blockers);
        let ids: Vec<EntityId> = blockers.iter().map(|(id, _)| *id).collect();
        assert_eq!(
            ids,
            vec![a, b],
            "MEASURED record_crowd kept {ids:?} for two bodies on the same raw \
             point: the dropped id never reaches the age test in \
             younger_must_go_round"
        );
    }
}
