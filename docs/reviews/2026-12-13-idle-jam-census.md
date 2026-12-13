# 2026-12-13 — idle-jam census: the ring is never-assigned newborns, not bump-to-idle (investigation note, no prod change)

Question inherited from the plan checkpoint: villagers going idle after villager-on-villager bumps, anchor "base-AI berry jam at tick ~1600", intended to become a stuck-retry-budget ADR (100 vs 30 ticks). Systematic-debugging Phase 1 only: reproduce + attribute, no fix proposed.

## What was measured (this box, release `ruage-headless`, seed 7, acceptance)

Dumps every 2000 ticks 16000–26000 plus endpoints (`/tmp/opencode/dump{T}.csv`, final-state only):

| tick | villagers (p1) | gather | return | idle ids |
|---|---|---|---|---|
| 16000 | 21 | 7 | 9 | [] |
| 18000 | 25 | 14 | 7 | [166,167,169] |
| 20000 | 29 | 10 | 11 | [137,167,169,171,172,173,174] |
| 22000 | 30 | 11 | 11 | [167,169,171,172,173,174,176] |
| 24000 | 30 | 10 | 12 | [137,167,169,171,172,173,174,176] |
| 26000 | 30 | 9 | 12 | [152,158,167,169,171,172,173,174,176] |

Idle ring stable from tick ~20000 through 36000 at TC-ring tiles (15,17),(15,16),(16,15),(17,15),(15,15),(14,15), carry 0, path 0. Trajectory check: ids 169/171–174/176 are born between ticks 16000–20000 and never move from spawn. Home berries (slot-1 ids 101–106) read 0.00 by tick 24000. Last engine refusal tick 16440: entity 2 `no walkable route from (23,19) to (21,15): the target is walled off`.

## Performance (measured)

- Census cost: 7 headless runs to 36000 ticks, ~10–12 s each wall (release). No suite run in this step (no prod change; dirty tree has 5 pre-existing reds in 4 binaries on HEAD per prior notes, not re-verified here).
- No per-tick probe exists yet: final-state dumps cannot say which share-pass outcome fired per second. The suspect chain (`step_shares` → `nodes_of_slot` empty or `start_gather_internal` NoPath → `share_moved` 40-tick + `share_failed` 600-tick stamps → silent `continue`) is read from code (`shares.rs`, `lib.rs:1742-1798`, `lib.rs:1566-1567`), not yet witnessed live.

## Stability (attacked)

- Against the bump hypothesis: gatherers hold contact and retry by design (`motion.rs:937-938`, no Idle arm on the press; `replan_goal` returns `None` for Gather so no re-plan, just `WaitBlocked` + `stalled` count). Only id 137 shows gather→idle-with-carry (1.00 at tick 20000), and it recovers to Return by 26000 — excursion, not jam. The ring's path=0/spawn-tile signature contradicts any movement cause.
- What could still be wrong: (a) deficit math not verified per slot — claimed total-deficit-equals-idle-count guarantees a pick attempt, but per-slot `need>0` + `free` search + node lookup each have their own `continue`; the probe must name which one fires. (b) The 822 s refusal is one sample; share failures between dumps are invisible. (c) Acceptance outcome `players=2` at 36000 (draw vs must-resolve gate) is flagged without A/B — could predate the slices.
- Verdict: NO new ADR (`0031-stuck-retry-budget` premise does not match measurement). DE/HD ladder stands as backup only (U33 band landed; 153015 destack + Manual p.65 in `docs/prior-art.md`). Next: per-tick probe pinning the share-pass outcome for the ring ids, then U-register row or test-first fix slice.
