# ADR 0024: arrivals seat crews apart — fifty jittered tries, blocked ground refused

- **D-id alias:** D356, D357
- **Status:** Signed 2026-12-02. Deleted 2 bank rows on sign-off: D356, D357; narrowed (not deleted) the arrival's place register row.

**Amendment 2026-12-07:** all-held flips from jam to wait, owner-signed. No production lines change with this record.

## Context

The brief ordered the older binary's full arrival procedure built fresh, expecting every man of a node piled on one ring tile. The tree contradicts the premise: the arrival rule already exists in two doors, and a rewrite onto the brief's shape would regress measured taking volume. This record pins the live rule, records the rejected alternative with its number, and records the ruled newer-game shape (fifty jittered tries refusing held bodies and blocked tiles, landed 2026-12-02) — no open unknown remains in this record.

## Decision

**A gatherer who crowds a taking man is seated apart, along a node face, over fifty tries.** The arrival seat (`crates/sim/src/lib.rs:3385-3500`) triggers on overlap — the Chebyshev test on the pair's radii against every other live unit — and refuses a man already taking (a working man is never moved off his place). Otherwise it takes the node's grown box as the contact surface, orders its four faces nearest-first from the crowded side, and tries fifty candidates round-robin: along each face, the pair's radii plus a hundredth, first round exact, later rounds jittered further outward only (deterministic xorshift seeded from mover and tick). A candidate wins only when no body holds it and its tile walks; every side held means the man does not take a held place — he retargets to the same-kind source in search distance, and where none stands in reach he waits: stands, keeps his order, retries. The jam is no longer legal at arrival. The seat is wired into the gather arm (`world/step.rs:1678`), beside the walk's own separation (steps cut at boxes, re-plans round standers), which covers clean same-side fixtures while the seat covers corner races. No clearance fit test: the face stands within the mover's radius of the node's own blocked tile by design, so bodies overlap tiles and the query is the tile's blocked state, like the walk's. The rule is uniform across every resource kind: bush, gold, and stone take the same path by construction, and a forager with no bush in reach stands.

**Spawns use the full procedure.** The spawn door (`world/placement.rs:60`, wired at `world/orders.rs:254`) steps a newcomer out by the two radii plus a hundredth on one of four randomly drawn sides, fifty tries, refusing off-map, unwalkable, low-clearance, and body-held candidates (`tile_walkable`, `clearance_at`, body loop). A clear spot is kept exactly — placement moves the newcomer, never an existing body.

**The face clamp stays because the number says so.** The dense twelve-man ring race piles without the seat (5,934 overlapped taking-pair ticks, deepest 7,491 raw against the 8,000 two bodies need) and separates with it (overlap 0, deepest exactly touching). A radial random-side variant of the seat, built as a temporary probe and removed, keeps separation but costs 29% of taking-pair volume (88,498 vs 123,982) — the radial step pulls men off the node's face so they stop taking. Pins: `gather_press_in.rs::crew_separates_in_a_crowd_race` (the gate — watched failing with the seat disabled, passing with it live), the pair-level `crew_separates_on_one_tree`-shape pin, the press-in pin, and the pre-existing spawn pin. The rename to the brief's procedure name is declined: the frozen bank and the live files cite the arrival seat, and a rename is churn with no behavioural content.

**What was unread is now landed as ruled, as amended.** The seat's fifty tries and obstruction refusal follow the ruled newer-game shape: fifty jittered face candidates refusing held bodies and blocked tiles, all-held waits (retarget in reach, else stand and retry), no clearance fit test. The older binary's placement procedure (side step, fifty tries, obstruction refusal) is located by function with presence-and-shape confirmed on this box. The newer-game bitmask rows around the gather action stay out of this record — that ignore-shape question belongs to the sibling movement record.

## Evidence (original game first, adjacent sources second, disagreements parked)

1. **Original game first.** The older binary's placement procedure is located by function with its side step, fifty tries, and obstruction refusal; presence-and-shape confirmed on this box (image base confirmed via PE header, code present at the address, dispatch chain visible one function down), with no literal re-derived at that resolution — the cited reading stands as the source, this box confirms shape, not each literal.
2. **Adjacent sources second.** Nothing in the neighbouring projects contradicts the survivor list; the face-clamp's taking-volume advantage is measured in-tree, not borrowed.
3. **Disagreements parked, not smoothed.** The seat checks blocked ground like the walk does (a candidate on a blocked tile is refused) but runs no clearance fit test by design — every face seat stands within the mover's radius of the node's own blocked tile, so bodies overlap tiles there and the query is the tile's blocked state. The spawn door keeps the full check (walkable plus clearance fit plus body-clear). The older binary's placement procedure and the newer game's all-held jam are the sourced shapes the wait ruling overrides: where every candidate is held, this tree retargets in reach else waits instead of keeping an overlapped place. Move-order crowds settle at contact under the crowd rule — stop at contact, younger around, older continues, corridor exception kept — and gather arrivals never take a held place to get there.

## What this commits us to

Gather arrivals separate crews along node faces over fifty jittered tries without moving working men, spawns separate by the full procedure, all-held waits (same-kind source in reach instead, else stand and retry), the rule uniform across every resource kind, and blocked ground is refused like the walk refuses it.

## Register rows (signed 2026-12-02)

- Narrowed on sign, not deleted: **the arrival's place** row — as written it describes the pre-seat tree (one ring tile, no body test), which the seat's existence refutes; the narrowed remainder is the ruled fifty-tries shape, now landed. Verdict keeps the row; no DEFECT row is deleted while behaviour still differs.
- Left OPEN, named: **the crowd's separation** row (move-order crowds included — out of gather scope); **U32** (the routing-engine question) lives in the sibling routing record; this record holds no open unknown.

## Sign-off checklist (pins green, verdict owed)

- [x] Pin tests green on this tree: race gate + pair pin + press-in (`gather_press_in.rs`), spawn pin pre-existing; full suite delta exactly the new tests, reds pre-existing on the absent generated pack
- [x] `cargo clippy --offline --all-targets -- -D warnings` clean, `cargo fmt --check` clean
- [x] Binary grounding recorded as presence-and-shape (not each literal) in the review note
- [x] Owner verdict: sign 2026-12-02.
- [x] On sign: narrow (not delete) the arrival row, MANIFEST per-D-id rows → 0024, `make decision-index`, regen live files, review note already exists (with Performance + Stability)
- [x] Amendment 2026-12-07: owner-signed (all-held jam → wait with in-reach retarget; uniform across resource kinds). Body sections carry zero row-number and zero record-number mentions. No production lines change with this record.
