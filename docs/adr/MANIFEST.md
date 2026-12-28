# ADR manifest (migration in progress)

Non-normative index. The rule text lives in the ADR itself: every ADR states each live rule in full sentences, with zero D-id or ADR-number mentions in its content sections, and any cross-ADR reference restates the rule in one sentence instead of a bare id (owner rule 2026-11-28). If a gloss in this table disagrees with its ADR, the gloss is wrong — fix the gloss. A bank row is deleted when its ADR is signed (owner rule 2026-11-26); this manifest keeps the mapping so the deletion is traceable. D13's row was deleted with ADR 0003 (correction recorded there). **End goal (owner rule 2026-11-30): D-ids go away entirely — from this manifest, from Status aliases, from checklists, from the index tooling.** Their stay is temporary: they are the traceability while the bank still exists. When the bank is empty, the sweep deletes every D-id mention and retires this manifest with it; what remains is ADRs, live files, and review notes, none of which name a D-id anywhere.

| D-id | ADR | State |
|---|---|---|
| D8 | `docs/adr/0001-no-game-data-in-git.md` | Signed 2026-11-25 |
| D4 | `docs/adr/0002-publish-engine-tooling.md` | Signed 2026-11-25 |
| D12 | `docs/adr/0003-generator-separate-repo.md` | Signed 2026-11-25 |
| D21 | `docs/adr/0004-permissive-licence.md` | Signed 2026-11-25 |
| D22 | — | Parked to next slice (bring-your-own-copy binds ADR 0001/0002) |
| D17 | `docs/adr/0005-four-layers.md` | Signed 2026-11-25 |
| D18 | `docs/adr/0006-target-shape.md` | Signed 2026-11-25 |
| D9 | `docs/adr/0007-fixed-point-domain.md` | Signed 2026-11-26 |
| D10 | `docs/adr/0008-scale-grains.md` | Signed 2026-11-26 |
| D16 | `docs/adr/0009-tick-rate.md` | Signed 2026-11-26 |
| D5 | `docs/adr/0010-dat-authoritative.md` | Signed 2026-11-26 |
| D6 | `docs/adr/0011-config-layer.md` | Signed 2026-11-26 |
| D15 | `docs/adr/0012-scenario-scope.md` | Signed 2026-11-26 |
| D15 (third clause: search half) | `docs/adr/0014-flat-tile-search.md` | Signed 2026-11-27 |
| D198 | `docs/adr/0013-script-harness-split.md` | Signed 2026-11-26 |
| D296 | `docs/adr/0015-three-tier-route.md` | Signed 2026-11-27 |
| D297 | `docs/adr/0015-three-tier-route.md` | Signed 2026-11-27 |
| D298 | `docs/adr/0015-three-tier-route.md` | Signed 2026-11-27 |
| D299 | `docs/adr/0015-three-tier-route.md` | Signed 2026-11-27 |
| D300 | — (premise and number withdrawn by D301, recorded in 0015) | Superseded 2026-11-27 |
| D301 | `docs/adr/0015-three-tier-route.md` | Signed 2026-11-27 |
| D302 | `docs/adr/0015-three-tier-route.md` | Signed 2026-11-27 |
| D304 | `docs/adr/0014-flat-tile-search.md` (budget rule retired there) | Signed 2026-11-26 |
| D305 | `docs/adr/0015-three-tier-route.md` (gate hole closed by geometry) | Signed 2026-11-27 |
| D303 | `docs/adr/0016-radius-tangency-retired.md` | Signed 2026-11-28 |
| D306 | `docs/adr/0016-radius-tangency-retired.md` | Signed 2026-11-28 |
| D307 | `docs/adr/0016-radius-tangency-retired.md` (conclusion survives, `0x20` gloss corrected) | Signed 2026-11-28 |
| D308 | `docs/adr/0016-radius-tangency-retired.md` | Signed 2026-11-28 |
| D309 | `docs/adr/0016-radius-tangency-retired.md` (stays open, recorded as retirement) | Signed 2026-11-28 |
| D310 | `docs/adr/0016-radius-tangency-retired.md` | Signed 2026-11-28 |
| D169 | `docs/adr/0017-gather-standoff-retired.md` | Signed 2026-11-28 |
| D170 | `docs/adr/0017-gather-standoff-retired.md` | Signed 2026-11-28 |
| D171 | `docs/adr/0017-gather-standoff-retired.md` | Signed 2026-11-28 |
| D172 | `docs/adr/0017-gather-standoff-retired.md` | Signed 2026-11-28 |
| D173 | `docs/adr/0017-gather-standoff-retired.md` | Signed 2026-11-28 |
| D180 | `docs/adr/0017-gather-standoff-retired.md` | Signed 2026-11-28 |
| D181 | `docs/adr/0017-gather-standoff-retired.md` (superseded by D293, retired here) | Signed 2026-11-28 |
| D182 | `docs/adr/0017-gather-standoff-retired.md` (cap half retired; re-target half shared with 0018) | Signed 2026-11-28 |
| D186 | `docs/adr/0017-gather-standoff-retired.md` (superseded by D199, retired here) | Signed 2026-11-28 |
| D188 | `docs/adr/0017-gather-standoff-retired.md` | Signed 2026-11-28 |
| D191 | `docs/adr/0017-gather-standoff-retired.md` | Signed 2026-11-28 |
| D192 | `docs/adr/0017-gather-standoff-retired.md` (gate retired; take-gate superseded by D285) | Signed 2026-11-28 |
| D199 | `docs/adr/0017-gather-standoff-retired.md` | Signed 2026-11-28 |
| D200a | `docs/adr/0018-crowd-collision-retired.md` (superseded by D200, retired here) | Signed 2026-11-28 |
| D200 | `docs/adr/0018-crowd-collision-retired.md` | Signed 2026-11-28 |
| D204 | `docs/adr/0018-crowd-collision-retired.md` (nudge half superseded by D239/D241, re-target stands here; partial closed by 0019) | Signed 2026-11-28 |
| D239 | `docs/adr/0019-pathing-adoption-retired.md` | Signed 2026-11-28 |
| D241 | `docs/adr/0019-pathing-adoption-retired.md` (D204 partial closed by this) | Signed 2026-11-28 |
| D205 | `docs/adr/0018-crowd-collision-retired.md` (built, measured not landable as written — carried) | Signed 2026-11-28 |
| D285 | `docs/adr/0020-take-gate-retired.md` | Signed 2026-11-28 |
| D286 | `docs/adr/0020-take-gate-retired.md` | Signed 2026-11-28 |
| D289 | `docs/adr/0018-crowd-collision-retired.md` | Signed 2026-11-28 |
| D290 | `docs/adr/0018-crowd-collision-retired.md` | Signed 2026-11-28 |
| D291 | `docs/adr/0018-crowd-collision-retired.md` | Signed 2026-11-28 |
| D292 | `docs/adr/0018-crowd-collision-retired.md` | Signed 2026-11-28 |
| D293 | `docs/adr/0018-crowd-collision-retired.md` | Signed 2026-11-28 |
| D294 | `docs/adr/0018-crowd-collision-retired.md` | Signed 2026-11-28 |
| D295 | `docs/adr/0018-crowd-collision-retired.md` | Signed 2026-11-28 |
| D175 | `docs/adr/0021-area-leftovers-retired.md` | Signed 2026-11-27 |
| D176 | `docs/adr/0021-area-leftovers-retired.md` | Signed 2026-11-27 |
| D177 | `docs/adr/0021-area-leftovers-retired.md` | Signed 2026-11-27 |
| D178 | `docs/adr/0021-area-leftovers-retired.md` | Signed 2026-11-27 |
| D179 | `docs/adr/0021-area-leftovers-retired.md` | Signed 2026-11-27 |
| D183 | `docs/adr/0021-area-leftovers-retired.md` | Signed 2026-11-27 |
| D184 | `docs/adr/0021-area-leftovers-retired.md` (guard; conformance UNVERIFIED) | Signed 2026-11-27 |
| D185 | `docs/adr/0021-area-leftovers-retired.md` | Signed 2026-11-27 |
| D187 | `docs/adr/0021-area-leftovers-retired.md` | Signed 2026-11-27 |
| D189 | `docs/adr/0021-area-leftovers-retired.md` (superseded by D200, retired here) | Signed 2026-11-27 |
| D193 | `docs/adr/0021-area-leftovers-retired.md` | Signed 2026-11-27 |
| D194 | `docs/adr/0021-area-leftovers-retired.md` | Signed 2026-11-27 |
| D195 | `docs/adr/0021-area-leftovers-retired.md` | Signed 2026-11-27 |
| D196 | `docs/adr/0021-area-leftovers-retired.md` | Signed 2026-11-27 |
| D197 | `docs/adr/0021-area-leftovers-retired.md` (removed by D279's re-port, recorded here) | Signed 2026-11-27 |
| D287 | `docs/adr/0022-relay-cut-gather-retarget-retired.md` | Signed 2026-11-28 |
| D288 | `docs/adr/0022-relay-cut-gather-retarget-retired.md` (taken list kept as choice here, dead by the seat-removal decision) | Signed 2026-11-28 |
| D341 | `docs/adr/0023-de-routing-solver-sees-bodies.md` | Signed 2026-12-02 |
| D350 | `docs/adr/0023-de-routing-solver-sees-bodies.md` | Signed 2026-12-02 |
| D356 | `docs/adr/0024-de-arrival-seats-crews-apart.md` | Signed 2026-12-02 |
| D357 | `docs/adr/0024-de-arrival-seats-crews-apart.md` | Signed 2026-12-02 |
| D207 | `docs/adr/0025-de-movement-pause-margin-ignore-contact.md` | Signed 2026-12-05 |
| D237 | `docs/adr/0025-de-movement-pause-margin-ignore-contact.md` | Signed 2026-12-05 |
| D331 | `docs/adr/0025-de-movement-pause-margin-ignore-contact.md` | Signed 2026-12-05 (bank section stays: planner question belongs to routing) |
| D52 | `docs/adr/0026-single-walk-formation-only.md` | Signed 2026-12-09 |
| D52a | `docs/adr/0026-single-walk-formation-only.md` | Signed 2026-12-09 |
| D240 | `docs/adr/0028-delete-on-signoff.md` | Signed 2026-12-11 |
| U39 | `docs/adr/0027-no-jump-tight-ring.md` | Signed 2026-12-10 |
| D53 | `docs/adr/0033-ground-passage-and-the-walk.md` | Signed 2026-12-16 (assigned ring places superseded by settle-at-contact, recorded there) |
| D84 | `docs/adr/0033-ground-passage-and-the-walk.md` | Signed 2026-12-16 |
| D98 | `docs/adr/0033-ground-passage-and-the-walk.md` | Signed 2026-12-16 |
| D98a | `docs/adr/0033-ground-passage-and-the-walk.md` | Signed 2026-12-16 (mechanism superseded by adoption; intent stands) |
| D102 | `docs/adr/0033-ground-passage-and-the-walk.md` | Signed 2026-12-16 |
| D109 | `docs/adr/0033-ground-passage-and-the-walk.md` | Signed 2026-12-16 (process lesson kept in Consequences) |
| D110 | `docs/adr/0033-ground-passage-and-the-walk.md` | Signed 2026-12-16 |
| D113 | `docs/adr/0033-ground-passage-and-the-walk.md` | Signed 2026-12-16 (bounds/fallback superseded by the geometric solver) |
| D114 | `docs/adr/0033-ground-passage-and-the-walk.md` | Signed 2026-12-16 |
| D117 | `docs/adr/0033-ground-passage-and-the-walk.md` | Signed 2026-12-16 (tile-only passage superseded by grown passage) |
| D127 | `docs/adr/0033-ground-passage-and-the-walk.md` | Signed 2026-12-16 (cap withdrawn by adoption; recorded retired here) |
| D131 | `docs/adr/0033-ground-passage-and-the-walk.md` | Signed 2026-12-16 (pair-step bound retired here; live crowd rules in 0018/0019/0025) |
| D132 | `docs/adr/0033-ground-passage-and-the-walk.md` | Signed 2026-12-16 |
| D134 | `docs/adr/0033-ground-passage-and-the-walk.md` | Signed 2026-12-16 |
| D135 | `docs/adr/0033-ground-passage-and-the-walk.md` | Signed 2026-12-16 (counter withdrawn with the cap) |
| D143 | `docs/adr/0033-ground-passage-and-the-walk.md` | Signed 2026-12-16 (flat-array implementation retired with the tile search; exactness rule stands) |
| D158 | `docs/adr/0033-ground-passage-and-the-walk.md` | Signed 2026-12-16 (investigation outcome recorded in Consequences) |
| D206 | `docs/adr/0034-constant-speed-collision-clock.md` | Signed 2026-12-16 (explicit owner verdict; earlier inference-based signing struck same day) |
| D210 | `docs/adr/0034-constant-speed-collision-clock.md` | Signed 2026-12-16 (no-clamp clause superseded by press floor; past step-through narrowed) |
| D210b | `docs/adr/0034-constant-speed-collision-clock.md` | Signed 2026-12-16 |
| D211 | `docs/adr/0034-constant-speed-collision-clock.md` | Signed 2026-12-16 (disc/octagon geometry retired for grown boxes) |
| D212 | `docs/adr/0034-constant-speed-collision-clock.md` | Signed 2026-12-16 (ring re-seed retired for corner-hold exit) |
| D213 | `docs/adr/0034-constant-speed-collision-clock.md` | Signed 2026-12-16 |
| D236 | `docs/adr/0035-villagers-solid-body-invariants-conformance.md` | Signed 2026-12-16 (explicit owner verdict; walk-through spec landed via soldiers-only guard + body-aware replan) |
| D242 | `docs/adr/0035-villagers-solid-body-invariants-conformance.md` | Signed 2026-12-16 (both adoption deletions stand refused as built; refined forms in their own records) |
| D247 | `docs/adr/0035-villagers-solid-body-invariants-conformance.md` | Signed 2026-12-16 (conformance set apart, own workspace, absent from the gate) |
| D248 | `docs/adr/0035-villagers-solid-body-invariants-conformance.md` | Signed 2026-12-16 (invariant 4 farm exception amended same day; spot cycle owed, follows via build-review-loop) |
| D250 | `docs/adr/0035-villagers-solid-body-invariants-conformance.md` | Signed 2026-12-16 |
| D251 | `docs/adr/0036-whole-steps-boxes-and-the-slide-retired.md` | Signed 2026-12-21 (constant speed; the one motion factor's writer unread, carried open) |
| D252 | `docs/adr/0036-whole-steps-boxes-and-the-slide-retired.md` | Signed 2026-12-21 (fold mechanism retired; whole-step-along-route integral) |
| D253 | `docs/adr/0036-whole-steps-boxes-and-the-slide-retired.md` | Signed 2026-12-21 (both slide fixes refuted; recorded retired) |
| D254 | `docs/adr/0036-whole-steps-boxes-and-the-slide-retired.md` | Signed 2026-12-21 (no-slide attempt; two walkable measures named) |
| D255 | `docs/adr/0036-whole-steps-boxes-and-the-slide-retired.md` | Signed 2026-12-21 (ground is a point test, things are boxes) |
| D256 | `docs/adr/0036-whole-steps-boxes-and-the-slide-retired.md` | Signed 2026-12-21 (step asks the game's two questions; planner half) |
| D257 | `docs/adr/0036-whole-steps-boxes-and-the-slide-retired.md` | Signed 2026-12-21 (three pieces reverted; place chosen without box fit) |
| D258 | `docs/adr/0036-whole-steps-boxes-and-the-slide-retired.md` | Signed 2026-12-21 (box-against-box proof; tree-size claim corrected in-row) |
| D259 | `docs/adr/0036-whole-steps-boxes-and-the-slide-retired.md` | Signed 2026-12-21 (walking at waypoints refuted; walk leg by leg) |
| D260 | `docs/adr/0036-whole-steps-boxes-and-the-slide-retired.md` | Signed 2026-12-21 (no facing in the mover; turn-costs claim withdrawn in-row) |
| D261 | `docs/adr/0036-whole-steps-boxes-and-the-slide-retired.md` | Signed 2026-12-21 (five pieces; the tile-centre corner named) |
| D262 | `docs/adr/0036-whole-steps-boxes-and-the-slide-retired.md` | Signed 2026-12-21 (endpoint projection; box-gap arrival) |
| D263 | `docs/adr/0036-whole-steps-boxes-and-the-slide-retired.md` | Signed 2026-12-21 (endpoint piece measured; short-planner question) |
| D264 | `docs/adr/0036-whole-steps-boxes-and-the-slide-retired.md` | Signed 2026-12-21 (legal standoff superseded by the always-answering solver) |
| D265 | `docs/adr/0036-whole-steps-boxes-and-the-slide-retired.md` | Signed 2026-12-21 (refusal traced; settle explanation corrected in-row) |
| D266 | `docs/adr/0036-whole-steps-boxes-and-the-slide-retired.md` | Signed 2026-12-21 (scenes not rules; seeded-stack hole handed to next group) |
| D267 | `docs/adr/0037-the-blunt-port-and-its-refinements.md` | Signed 2026-12-21 (placement separation adopted; newcomer steps aside, nothing standing moves) |
| D268 | `docs/adr/0037-the-blunt-port-and-its-refinements.md` | Signed 2026-12-21 (already-inside exemption deletion refuted by its own numbers) |
| D269 | `docs/adr/0037-the-blunt-port-and-its-refinements.md` | Signed 2026-12-21 (standing-man reproduction; two defects measured, hole carried to the port refinements) |
| D270 | `docs/adr/0037-the-blunt-port-and-its-refinements.md` | Signed 2026-12-21 (three reports: follower slot measured, two probes malformed — no number claimed for those) |
| D271 | `docs/adr/0037-the-blunt-port-and-its-refinements.md` | Signed 2026-12-21 (crowd ring superseded: every man to the ordered spot, press-in governs) |
| D272 | `docs/adr/0037-the-blunt-port-and-its-refinements.md` | Signed 2026-12-21 (repath-out-of-overlap refuted; churn manufactures past exemptions) |
| D275 | `docs/adr/0037-the-blunt-port-and-its-refinements.md` | Signed 2026-12-21 (fidelity first; a measurement prices a divergence, never licences keeping it) |
| D276 | `docs/adr/0037-the-blunt-port-and-its-refinements.md` | Signed 2026-12-21 (cap and slide go; order reversed on measurement — stopper first, slide second) |
| D277 | `docs/adr/0037-the-blunt-port-and-its-refinements.md` | Signed 2026-12-21 (ground is a point, things are boxes under stamped footprints, plan keeps the radius) |
| D279 | `docs/adr/0037-the-blunt-port-and-its-refinements.md` | Signed 2026-12-21 (blunt port as built, superseded piece by piece by the refined signed forms) |
| D281 | `docs/adr/0037-the-blunt-port-and-its-refinements.md` | Signed 2026-12-21 (mover re-plans round bodies; route clock is the order's, a re-plan never restamps) |
| D282 | `docs/adr/0037-the-blunt-port-and-its-refinements.md` | Signed 2026-12-21 (plan keeps a body's clearance, not its tile; drawn-pause half superseded by fixed pauses) |
| D283 | `docs/adr/0037-the-blunt-port-and-its-refinements.md` | Signed 2026-12-21 (hard never-deeper veto reverted: the crowd freezes; depth-relative press floor governs) |
| D284 | `docs/adr/0037-the-blunt-port-and-its-refinements.md` | Signed 2026-12-21 (self-brake removed; ignore gated on moving mates, soldiers only in the refined form) |
| D320 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (fresh-stamp re-plan superseded by the no-restamp route clock; past chain completed, then refined) |
| D321 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (seat shuffle retired; it was measuring its own grave) |
| D322 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (refinement to the edge crossing; tier dormancy measured in a match) |
| D323 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (descent anchored on the start in the binary too; dormancy is parity, not a defect) |
| D324 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (body avoidance kept; removal measured faster and refused (walks men through each other)) |
| D325 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (stand chosen for buildings only; a resource route ends at the node's own point) |
| D326 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (hierarchy conformance row retired with the tiers it pinned) |
| D327 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (cost table read straight; terrain bits 3/6 prices, the 2000 row is the run grid, not bodies) |
| D328 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (dead 2000 body-pricing branch removed; terrain-bit names carried open) |
| D329 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (255-entry body-list cap unimplemented by measurement (hashes identical to 400 bodies)) |
| D331 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (planner sees a body the mover stands inside (planner half; collision half signed in ADR 0025)) |
| D332 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (ground refusing a step re-plans the same tick) |
| D334 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (the 25x figure is the budget, not a weight; hierarchy never ran for units; disc test superseded by boxes) |
| D335 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (conformance sequence laid out; online crosscheck corrections folded in) |
| D336 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (20,000 cap re-pinned as a witness; reachable goal answered at the goal) |
| D337 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (frontier key is g + octile; rounding hole in the mover exposed and closed) |
| D338 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (tier avoid gate dropped; the descent is the clause that binds) |
| D339 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (a body collides as a box, never as a centre-distance disc) |
| D340 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (substitution counter read (sequence step 5); three-refusal form settled 2026-12-23) |
| D342 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (the 300 row prices beside gold/stone mines only; retired with the tier) |
| D343 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (refined waypoint is the crossing the straight line makes with the shared edge) |
| D344 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (descent floor 1 tried and put back; tier routes measured worse than flat) |
| D345 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (floor restored and both gates kept; the tier answers and loses) |
| D346 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (follow the game's route: smoothing pass and level-0 answer (tier retired by the geometric record)) |
| D347 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (level 0 is answered by the levelled search in the game, not by ours; dormancy parity) |
| D349 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (a spent route still has a goal; the plan's ignore clause means what it says) |
| D351 | `docs/adr/0038-tier-two-sleeps-and-geometry-answers.md` | Signed 2026-12-28 (a held place is not re-seated; press-in fixtures stand, reseat branch unlanded) |
| D311 | `docs/adr/0039-reach-to-the-footprint-load-leaves-at-the-wall.md` | Signed 2026-12-28 (reseed bracket withdrawn by its successor probe (fault upstream, not arm or placement)) |
| D312 | `docs/adr/0039-reach-to-the-footprint-load-leaves-at-the-wall.md` | Signed 2026-12-28 (reach measured to the footprint, not the anchor point; number unchanged, fixture fault ours) |
| D313 | `docs/adr/0039-reach-to-the-footprint-load-leaves-at-the-wall.md` | Signed 2026-12-28 (quarter-tile rescue clause deleted; load leaves at the wall (no-slack fence-or-yard form governs)) |
| D316 | `docs/adr/0039-reach-to-the-footprint-load-leaves-at-the-wall.md` | Signed 2026-12-28 (nearest-stand inference withdrawn by its successor row; both changes reverted) |
| D317 | `docs/adr/0039-reach-to-the-footprint-load-leaves-at-the-wall.md` | Signed 2026-12-28 (man was a tile away, walking was right; compass ring narrowed to a tidiness item) |
| D318 | `docs/adr/0039-reach-to-the-footprint-load-leaves-at-the-wall.md` | Signed 2026-12-28 (economy figure corrected: stockpile more than doubles; entity count is not throughput) |
| D353 | `docs/adr/0039-reach-to-the-footprint-load-leaves-at-the-wall.md` | Signed 2026-12-28 (drop site is the nearest relevant wall, TC universal; gold-stall consequence carried open) |
| D1–D3, D7, D11, D14, D19, D20, D23–D51, D54–D83, D85–D97, D99–D101, D103–D108, D111–D112, D115–D116, D118–D126, D128–D130, D133, D136–D142, D144–D157, D159–D168, D174, D190, D201–D203, D208–D209, D214–D235, D238, D243–D246, D249, D273–D274, D278, D280, D314, D315, D319, D330, D333, D348, D352, D354, D355, D358 | — | Pending, in trunk order |

Rulings made this slice:
- ADRs numbered from 0001 in migration order (Q11 amended 2026-11-25: owner was wrong; old bank deleted at the end, so no permanent collision). Superseded 2026-11-26: bank rows are deleted on sign-off instead (owner rule), so no terminal bulk deletion.
- Hygiene rows carry explicit "not a game-behavior claim" instead of a fake game citation.
- D22 deferred to keep this slice to four.
