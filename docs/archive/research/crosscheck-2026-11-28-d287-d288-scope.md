# Crosscheck 2026-11-28: scope of the retired rules in ADR 0022 (D287/D288)

Question: do "ring laid once / no re-seat; walk stands; gather re-target to nearest
same-kind" apply only to resource gathering, or also to construction sites, repairs,
and other villager jobs?

## 1. The tree

All three retired mechanisms live exclusively in the `Task::Gather` arm and its
helpers. No other `Task` variant touches them.

- `nearest_like` (spent node re-task): `crates/sim/src/world/step.rs:1558`
  (node emptied under a walking man) and `:1717` (take of 0 on an empty node with
  empty hands). Both inside `Task::Gather { node, .. }` (`step.rs:1539`).
  `gather.rs:nearest_like_in` (`gather.rs:77`) matches `EntityKind::Resource`,
  live animal `EntityKind::Unit`, and finished-farm `EntityKind::Building`
  (`gather.rs:129-161`) — i.e. gatherable nodes only, never construction sites.
- `nearest_like_free` (refused-square re-task): only `step.rs:1617`, inside the
  Gather arm, gated on `is_resource` (`step.rs:1564-1567`, `:1609`). Farm
  buildings gathered-from go through the Gather arm too, but the stalled-refusal
  branch explicitly requires `EntityKind::Resource`.
- `retask_workers` / `count_refused_squares` / `square_refusals` / `STALLED_TICKS`:
  `step.rs:88`, `:94`, `:332-357`, `:922`. Produced only by the Gather arm
  (`:1619-1631`) and consumed only by `retask_workers` → `start_gather_internal`.
  No other arm pushes `retasks` or `square_refusals`.
- `Task::Build` arm (`step.rs:1359-1483`): no ring, no seat, no `nearest_like`,
  no refusal counting, no re-task. A blocked builder steps toward
  `next_waypoint` / `edge_out` / `footprint_centre` and otherwise stands; a
  finished site stands the builder down (`step.rs:509-510`). Multiple builders
  per site are normal (queued sites, `JoinBuild`).
- `Task::Return` arm (`step.rs:1484-1538`): no re-target. A carrier walks to
  `wall_point` and deposits at the wall (`at_the_wall`, D313); no search for
  another drop site exists anywhere in the arm.
- `Task::Hunt` arm (`step.rs:1808-1838`): walks waypoints, no retarget. (The
  Gather arm *orders* the hunt via `work.hunts`, `step.rs:1651-1653`, but the
  Hunt walk itself has no nearest-like logic.)
- Repair: there is no `Task::Repair` in the tree. `Task` enum (`lib.rs:482` ff.)
  has `Build`, `Gather`, `Return`, `Hunt`, `Attack`, `Garrisoned`, `Idle`, …;
  repair is an unresolved sentinel (`repair_hp_per_second = -1.0`,
  `docs/archive/research/dependency-tree.md:135`, item M7). Nothing to apply to.
- "Walk stands" (no `finish_blocked_orders`/`beside`, refusal never ends an
  order, `motion.rs:148-149`) is generic movement machinery and holds for every
  task — but that generality comes from the motion layer, not from D287/D288
  evidence.

## 2. The original game

- `docs/archive/research/gather-seating-evidence.md`: all three player-report
  classes are about **gatherers** — Capoch (3 villagers, one tree, stand still),
  the corner-tree trick (blocked gatherer re-tasks to closest available target,
  forum 289465; r/aoe2; aoe2mc `NEXT = 5`), wedged villagers (forum 78029).
  **No evidence about construction-site seating or repair re-targeting**: no
  report of builders bumping at foundations, no re-task off a finished/empty
  site. Stated as absence, not as a claim that builders do not re-target.
- `movement-in-the-binary.md`, `behaviour-diff.md`, parity-plan P8: no
  construction-seating or repair reads found (grep for construction/builder/
  repair/foundation in `docs/archive/research/` returns only gates stats,
  dependency-tree items, and AI-script notes — nothing on site seating).
- Corpus read (`FUN_004aaea0`, `FUN_004b90f0`) covered gather actions only; no
  builder-placement function was located.

## 3. Adjacent sources (facts only, never copied)

- openaok `FindStandingSpot` (`docs/prior-art.md:1390-1407`): per-asker perimeter
  scan with a taken list, used for approach generally — `4b7ab96` extends it to
  soldiers set on a building, spread along walls. openaok's computer builder
  picks the crew by shortest walk after the site and orders approach cells by
  distance (`prior-art.md:562-575`). These are the neighbour's design choices,
  not game evidence (per D288's own rule: never cite a sibling as evidence
  about the game).
- genie: nothing on builder placement cited in prior-art beyond construction
  rate/timing.

## Verdict per activity

| Activity | Verdict | Basis |
|---|---|---|
| Gather (trees/mines/bushes) | **Applies** | `nearest_like`/`nearest_like_free`/`retask_workers`/`STALLED_TICKS` all live in the Gather arm; player reports + corpus absence are gather-specific |
| Animals (hunt/herd nodes) | **Applies (gather side)** | Same-kind match includes family/farm branches (`gather.rs:138-160`); the Hunt *walk* itself has no retarget |
| Return-to-drop | **Does not apply** | Return arm has no re-task; carrier banks at the wall, never picks another drop site |
| Construction | **Does not apply (vacuous)** | Build arm never had a ring/seat/refusal-count mechanism; "laid once" holds trivially because nothing is ever laid |
| Repair | **Unknown — no such job** | No `Task::Repair` exists (M7 sentinel); scope question is moot until repair lands |
| Other jobs (Hunt walk, Attack, Idle) | **Does not apply** | No arm except Gather reads `square_refused` or pushes `retasks`; walk-stands holds for all walks but via generic motion code, not this ruling's evidence |
