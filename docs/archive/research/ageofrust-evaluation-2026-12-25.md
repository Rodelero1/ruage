# jurrian/ageofrust — evaluation and cooperation options (2026-12-25)

Owner-requested evaluation of `https://github.com/jurrian/ageofrust` at clone HEAD
`9c2138cc8cd28b0bb1b84d54463fc5524047fa6c` (2026-12-24, "Version 1.0.0: The Age of
Kings' rules with its own assets"), cloned read-only to `/tmp/opencode/ageofrust-eval`.
Facts about their tree are cited as `path:line` at that HEAD. Nothing of theirs is
copied into this repo; this note records facts with provenance, per the prior-art
licence rule (below).

## What it is

- **Age:** repo created 2026-12-17; 512 commits through 2026-12-24, all authored by
  Jurrian Tromp (one commit by `ATromp1`); most commits carry a Claude Sonnet
  co-author line. 0 stars, 0 forks at evaluation time; 2 issues ever (1 closed
  `[TEST]`, 1 open: #2 "Units are walking through each other"); 0 pull requests.
  One-developer velocity, AI-assisted, worktree-per-feature (`CLAUDE.md:14-26`).
- **Size/shape:** ~74,638 lines of Rust in 199 files (counted in the clone), 9
  crates: `oar-core` (fixed point, RNG, checksums), `oar-data`, `oar-sim`,
  `oar-net` (QUIC lockstep), `oar-maps` (DE random-map script runner), `oar-ai`,
  `oar-convert` (install → engine data), `oar-game` (Bevy client), `oar-bench`.
  Edition 2024, workspace version 1.0.0 (`Cargo.toml:5-8`).

## README says DE; the repo says AoK — resolution

The README front half says the game reads your copy of **Definitive Edition**
(`README.md:18-22`, quickstart `:87-88`; "62 civilisations, 438 unit types,
469 technologies", `:33-35`). That text is stale. The decision record inside the
repo is explicit and repeated:

- `docs/roadmap.md:3` — "The reference for the rules changes from Definitive
  Edition to the original *Age of Empires II: The Age of Kings*… DE's rules
  become the next major release" (decided 2026-12-19).
- `docs/roadmap.md:7-9` — why: DE's executable is Arxan-encrypted; AoK's
  (`GAME/EMPIRES2.EXE`, dat `VER 5.7`) is not encrypted and decompiles whole.
- `docs/roadmap.md:13-19` — **1.0.0: AoK's rules and AoK's assets; 2.0.0: DE's
  rules.** `CLAUDE.md:5-7` states the same as a working rule.
- The converter carries both readers: `crates/convert/src/aok/` (AoK disc/ISO,
  `.drs` art) and `crates/convert/src/dat/` (DE `.dat`). DE content stays in the
  converted data for save compatibility but is not offered in 1.0.0
  (`docs/roadmap.md:77`).

So: **current reference = AoK 1999; DE = written plan for 2.0.0.** We target
HD 5.7 (`README.md:3-6` here). Three different rungs of one engine lineage —
AoK, HD, DE — which is exactly what makes fact exchange useful and label-bearing,
and code convergence unlikely.

## Engineering evidence (checked here, not taken from their claims)

- **Tests:** 875 `#[test]` functions workspace-wide by count. Run in this
  environment: `cargo test -p oar-core -p oar-sim` (online; `--offline` fails on
  uncached `ron`) — **325 passed, 0 failed, 4 ignored** (core 41; sim lib 268;
  golden 6; 1; save fixtures 9). The Bevy `oar-game` crate was not built here;
  game-crate claims are read, not run.
- **Determinism:** Q47.16 fixed point in `i64` for all sim quantities
  (`crates/core/src/fixed.rs:9-16`), seeded RNG, state checksums, 20 ticks/s
  (`crates/sim/src/command.rs:15`). Same determinism-first stance as our
  `crates/fixed`; different representation, so saves/replays are not
  interoperable without a converter.
- **Unknowns discipline:** `docs/de-unknowns.md` (602 lines, 72 `U-…` entries)
  — every unsettled rule listed with *Ours / Known / Leads / Find it*, stand-ins
  named in code by their `U-…` id, an entry removed only with its source
  (`:9-16`). `docs/aok-rules.md` carries per-rule function addresses in
  `EMPIRES2.EXE`; `docs/aok-unread-fields.md` is a mechanical audit of dat
  fields the converter does not carry. This is the same shape as our U-register
  and ADR evidence rule — the cultures are compatible.
- **CI/release:** 3-platform CI (`.github/workflows/ci.yml`) and tag-gated
  builds (`build.yml`); changelog-driven versioning with save-format migration
  rules (`CLAUDE.md:35-69`). Read, not run here beyond the test run above.
- **Playable scope we do not have:** Bevy client with DE/AoK interface art,
  audio, minimap, fog, control groups (`README.md:42-53`); lockstep QUIC
  multiplayer with desync detection; RMS scripts actually running; a computer
  player; named save slots with migrations. We have a deterministic sim,
  software-rasteriser view (`crates/view`, winit+softbuffer), headless runner,
  window Save/Load — no netplay, no RMS runner, no AI opponent.

## Where they are behind us (movement, the axis this tree knows best)

- **Collision:** squares from AoK `0047a080` (`crates/sim/src/collision.rs:1-9`,
  `docs/de-unknowns.md:37-41`) — independent corroboration of our settled
  bodies-as-boxes (ADR 0036). But **walkers pass through each other** and overlap
  is soft-pushed apart: a named stand-in (`U-MOVE-1`), still open as issue #2.
  We settled refusal/pause/re-plan behaviour in ADR 0036/0037.
- **Formations:** each unit at its own speed (`U-MOVE-2`, `de-unknowns.md:43-46`);
  ours is settled at slowest-member speed (ADR 0033) — their "lead" is our rule,
  HD-rung labelled.
- **Pathfinding:** tile flow-field/Dijkstra after openage
  (`crates/sim/src/pathfinding.rs:1-6`), terrain-cost-weighted (10/14 per terrain
  cost unit). We retired our tiered version of that family for a geometric
  solver (ADR 0036/0038) — their route *choice* prices terrain; per your
  2026-12-24 stance we treat all walkable terrain the same, so this is a
  recorded divergence either way, not an adoption candidate.
- **Combat/economy unknowns** they queue as "measure in DE" (`U-COMBAT-1…16`):
  damage rounding, reach measurement, swing timing, target choice. We hold HD
  conformance fixtures for several of these shapes. HD ≠ DE ≠ AoK, but labelled
  cross-rung evidence beats an unlabelled guess in both registers.

## One direct corroboration found during evaluation

Their AoK dat reader (`crates/convert/src/aok/units.rs:125-163`) reads the
combat block in the order `defense_terrain_bonus` (i16) → **`max_range`** (f32)
→ `blast_width` → `reload_time` → …, naming the field `Combat.max_range`. That
is a second implementation naming the same slot we identified by loader-order
mapping as `MaxRange` at HD unit-type `+0x154` (inferred-strong,
`docs/archive/research/tier-cost-open-items-owner-followup.md` Q3). Caveat kept:
their AoK layout has no `bonus_damage_resistance` float beside it (their DE
reader has one separately, `crates/convert/src/dat/units.rs:240`), so this
corroborates the name candidate for the slot; it does not by itself prove the
HD offset, and no defining name string exists in the HD/DE binaries.

## Licence boundary (the hard constraint)

- ageofrust: **GPL-3.0-or-later** (`LICENSE`, `Cargo.toml:8`).
- ruage: **MIT OR Apache-2.0** (`README.md:59-62` here); the GPL importer already
  lives in a separate repository for exactly this reason (`README.md:34-38`).
- Consequence, same as openage (GPL-3.0) and genie (AGPL-3.0) in prior-art:
  **no code from ageofrust enters `crates/`.** Facts — binary reads, dat layouts,
  measurements — cross with provenance and rung labels. Code-level cooperation
  is possible only inside their GPL tree, or in a GPL-separate boundary here
  (the ruage-tools shape), never by merging.

## Cooperation options

Costs are in owner/agent time; "licence-safe" means facts-only or GPL-contained.

| # | Option | Cost | Licence | What it buys |
|---|--------|------|---------|--------------|
| A | **Watch only** (recorded here + prior-art) | ~0 | safe | Stops re-deciding; silent duplicate effort continues; their 2.0.0 DE pivot may drift toward our HD target unnoticed |
| B | **Facts-only exchange** *(recommended first)* | one drafted intro message; owner sends it | safe both ways | Swap unknown lists rung-labelled: we give formation rule, square-collision read, HD margin/driver trace; we ask for AoK movement-blocking read (`U-MOVE-1` find-it), terrain-descriptor and action-field names for our open items. Tests goodwill at near-zero cost |
| C | **Time-boxed joint RE** on shared unknowns | days of RE, after B replies | safe (facts) | Terrain-bit names, collision inset, action `+0x24` name, movement blocking — AoK exe readable on their side, HD on ours, same engine lineage |
| D | **Differential fixtures** | medium-high: formats differ (fixed-point, saves, scenarios) | safe (scenarios are facts) | Shared seed+order scenarios compared across AoK/HD/DE builds; catches rule misreads on both sides |
| E | **Code slices in a GPL boundary** | medium; review burden; goals differ | GPL-contained only (their tree, or a separate GPL repo here) | e.g. a `U-MOVE-1` movement-blocking slice in ageofrust written from AoK reads; or RMS-runner facts turned tool-side. Never into `crates/` |
| F | **Convergence/merger** | very high | blocked (GPL vs MIT/Apache) | Not recommended: AoK-first vs our HD 5.7, Bevy vs own view, licence mismatch, 8-day one-author churn vs our ADR-gated pace. Revisit only if they pivot or seek co-maintainers |

**Recommendation: B now, C if B gets a reply, A is already done by this record.**
No external contact has been made. Any message to their repo is the owner's step;
a draft can be prepared here for inspection first.

## Risks / unknowns about them

- **Bus factor 1**, AI-session-produced at high velocity: quality evidence above
  is real (tests pass here) but integration depth (Bevy game crate) was read,
  not run; long-term maintenance is unproven — the repo is 1 week old.
- **README staleness** (DE front half vs AoK body) shows docs lag their pivot;
  expect the same lag elsewhere — verify per claim, as done here.
- **Their 2.0.0 DE plan** needs DE measurements we cannot supply from HD reads;
  do not oversell HD evidence as DE evidence in any exchange (rung labels).
