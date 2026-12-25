# Prior-art watch

## 2026-12-25 — jurrian/ageofrust evaluated: AoK-first playable Rust engine (GPL-3.0); facts-exchange proposed, no code crossing

Owner-requested evaluation at clone HEAD `9c2138c` (2026-12-24, v1.0.0). Full evidence: `docs/archive/research/ageofrust-evaluation-2026-12-25.md`. Read-only clone `/tmp/opencode/ageofrust-eval`; nothing copied.

- **What it is:** from-scratch Rust AoE2 engine, repo created 2026-12-17, 512 commits in 8 days all by Jurrian Tromp (+Claude Sonnet co-author lines), ~74,638 LOC, 9 crates (`oar-core/data/sim/net/maps/ai/convert/game/bench`). Deterministic Q47.16 fixed point, seeded RNG/checksums, 20 ticks/s; Bevy client, QUIC lockstep netplay, RMS runner, AI, versioned saves — playable scope we lack (no netplay/RMS/AI here).
- **Target — README stale, roadmap AoK:** README front (`:18-22`, `:87-88`) still says "reads your own copy of Age of Empires II: Definitive Edition" (62 civs/438 units). Superseded inside the repo: `docs/roadmap.md:3,7-9,13-19` + `CLAUDE.md:5-7` make **The Age of Kings (VER 5.7 disc, exe unencrypted)** the 1.0 reference — DE's exe is Arxan-encrypted — with DE rules as planned 2.0.0. Converter carries both readers (`crates/convert/src/aok/`, `crates/convert/src/dat/`). We target HD 5.7: three rungs, one lineage.
- **Quality evidence (run here):** `cargo test -p oar-core -p oar-sim` — 325 passed / 0 failed / 4 ignored; 875 `#[test]`s by count; 3-platform CI read. 72 `U-…` unknowns (`docs/de-unknowns.md`), stand-ins named in code, removed only with source — same discipline family as our U-register. Bevy game crate read, not built here.
- **Movement axis (we are ahead):** square collision from AoK `0047a080` corroborates bodies-as-boxes (ADR 0036), but walkers pass through each other — named stand-in `U-MOVE-1`, open issue #2; formations at own speed (`U-MOVE-2` vs our settled slowest-member); tile flow-field pathfinding after openage (`crates/sim/src/pathfinding.rs:1-6`) vs our retired tiers/geometric solver (ADR 0036/0038).
- **Corroboration:** their AoK dat reader names the combat float after `defense_terrain_bonus` as `Combat.max_range` (`crates/convert/src/aok/units.rs:132,163`) — second implementation naming the slot we inferred as `MaxRange` at HD `type+0x154`; AoK layout lacks the adjacent DE `bonus_damage_resistance` float, so corroboration, not proof.
- **Licence: GPL-3.0-or-later** vs our MIT OR Apache-2.0. **Never copy code into `crates/`** (ruage-tools separate-GPL-repo is the only code boundary); facts cross with provenance + rung labels, as with openage/genie. Cooperation options A–F in the evaluation note; recommendation: facts-only exchange first (owner-sent), then time-boxed joint RE if accepted. No external contact made.

## 2026-12-23 — owner follow-up: the driver traced whole, `type+0x154` = MaxRange (inferred), unit families closed by dat Type

Owner-directed follow-up (order DE → HD → decomp → openaok; rung per claim). Full evidence: `docs/archive/research/tier-cost-open-items-owner-followup.md`. `/tmp` tooling had been wiped by reboot; rebuilt Ghidra 12.2 + `rea-agents@7.2.0`, targeted decompiles only.

- **Driver (HD, direct):** order appliers `FUN_0080c650`/`FUN_0080d6d0` → group assembly (`FUN_007d9380`, `group.cpp` assert) → dispatcher `FUN_007da540` (slot-42 `+0xa8` on group units until one returns ≠ −1) → by action code: installer-by-proxy `FUN_007dad40` (margin = slot-42 out-float), `FUN_007dab30` (margin = group `+0x11c` slot-75 minimum), direct search `FUN_007daee0` (all type classes ∈ {4, 0x3a, 0x15, 0x3d}), or margin-0 installer. Slot-42 A-impl `FUN_004b00f0`: out-float = action-descriptor `+0x24` (or slot-75/1.0 for code `0x68`); family-B slot 42 always −1/0. Mover repaths reuse stored group `+0x360` (+2.0 on store when target present). DE strings, decomp, openaok: no equivalent found.
- **Field `type+0x154` = `MaxRange`, inferred-strong:** HD Combat loader `FUN_00892120` mapped by genieutils Combat field order, anchored at BaseArmor's <11.52 byte gate, BreakOffCombat byte (`+0x168`) and the GraphicDisplacement float triple used as XYZ (`FUN_005a7b80`); behavioural gates (`>1.0` ranged, neighbour `+0x158 > 0` splash) cohere; dat values villager/knight/militia 0.0, archer 4.0. No defining name string in HD/DE (85 `&name` strings enumerated: only `&search_radius`/`&work_rate`); a duplicate `+0x154` loader read is recorded unexplained. Alternatives ranked in the note, all weak.
- **Unit families by dat Type (HD factory `FUN_008d21e0`→`FUN_008af9e0`, direct):** slot-75 → `type+0x154` for types **50/60/70/80** (exhaustive `.rdata` scan: exactly four vtables); **type 30 only** for vtable `0x9e82c0` (returns 0); type 40 intermediate (slot 75 = 0, slot 42 = A impl); types 10/20/25 stub-0. Types 40/50 have zero x1-dat units. C++ class names unknown in every rung — not guessed.

## 2026-12-22 — HD by REA 7.2.0: the window margin traced, substitution corroborated, resolver callers classified

Follow-up to the 2026-12-21 entry below. REA `rea-agents@7.2.0` (npx) + Ghidra 12.2 in `/tmp/opencode`, checkpoint mode on; `decompile-all` wrote 10,851 functions to `/tmp/opencode/hd-pseudo/` before hanging on `FUN_0077ef20` (excluded; `--resume`+range selected 0, targeted calls used after). HD exe sha256 `cbd10d81…`, base `0x400000`, no PDB symbols. Full evidence in `docs/archive/research/tier-cost-open-items.md` (REA pass section).

- **Margin (item B) — traced.** Setter `FUN_007f0be0` has exactly 2 call sites, both in descent `FUN_007ee980` (margin = param_7). Switch `FUN_008000d0` passes caller margin through, **forced to 0 for target class `0x21`**; `h` = both type `+0x34` radii summed. Order-level sources: literal 0 (`FUN_00528650`), literal 1.0 (`FUN_00533da0`), one unit's vtable slot 75 (`FUN_00529590`, `FUN_0052ff40`×2, `FUN_0052a250`×2), group minimum of slot 75 (`FUN_005130d0`, seed 16.0). Slot 75 by family vtable (aligned patterns cross-checked): returns **`*(float*)(type+0x154)`** (`FUN_005aabd0`, family A incl. base ctor `FUN_005a7390`) or **0** (`FUN_00439da0`, family B `0x9e82c0`, ctor `FUN_008a1350`). Mover repath margin = path `+0x20` float: init 0 (`FUN_007fd4b0`), installed by `FUN_007ff790`, propagated path-to-path in `FUN_008a4360`/`FUN_007f4330`, originating as param_4 of high-level installer `FUN_007db2a0` (its callers untraced). Still open: dat field name at `type+0x154`, A/B class names, the driver above `FUN_007db2a0`.
- **Substitution (item A) — corroborated.** `FUN_008a4360`: reach vcall `+0x2c8` returns 2/1; else `2 < in_ECX[0x52]` (counter `+0x148`, third consecutive) takes the identical deferred-advance arm (`FUN_007ff650`). Witness in our engine still owed.
- **Held place (item C) — resolver callers classified.** HD resolver = `FUN_008b5090` (`stat_obj.cpp`, step extents + 0.01, 50 tries, obstruction + accept vcalls). 8 call sites, all step-aside/reposition helpers (`FUN_004a5b40`, `FUN_00816a60`, `FUN_008b4c50`, `FUN_008c47e0`, `FUN_008c7570`×2 player-change shaped, `FUN_008c8af0`, `FUN_008ca460`) — none a gather loop. Original gather re-seat still unfound; owner call unchanged.

## 2026-12-21 — tier/cost open items: substitution, search-window margin, held-place re-seat (DE, HD, decomp, openaok)

Question: the three items the ADR 0038 draft carries open. Order per owner: DE, HD, decomp, openaok. Full note: `docs/archive/research/tier-cost-open-items.md`. Installs read-only; clones `/tmp/opencode/openaok` @ `3dc1c63`, `/tmp/opencode/decomp` @ `84f354f` (blobless).

- **Substitution.** DE: a 287,424-line strings pass over `AoE2DE_s.exe` has none of the HD mover log lines (no mid-level/smoothing/tile-based/faking/repathing) — the DE mover was rewritten, strings cannot settle an internal counter either way. HD: verbatim arm present (strings line 8781, `mConsecutiveSubstituteCount ... faking it`) — reading stands, implementation witness still owed. Decomp (AoC/PS2): mover slices are assembly/stubs, no counter — consistent with the older twin loop having no arm. OpenAOK: advance-on-reach only, closed ground → bounded re-plan (`kMostReplans = 4`); no skip-anyway counter.
- **Window margin/driver.** DE: no readable margin strings. HD: the per-waypoint ladder strings are verbatim (mid-level → smoothing → straight → tile-based), no "margin" string exists, and the pseudo-C corpus margin sites were read from is no longer on this box — the per-unit virtual at `+0x12c` is unreadable today. Decomp: the window's storage is located — pyramid search bounds test rect fields at grid `+0xF4..+0x100` shifted by level (`func_001D3EB0` PC branch) — but no margin setter/caller in the slices read. OpenAOK: no window at all; whole-grid A* with a caller-visible expansion count.
- **Held-place re-seat.** DE: arrival seating (50 jittered face candidates refusing held bodies) already read and landed earlier; no DE gather re-seat evidence. HD: placement resolver stands (`func_002699A0`), no gather seat-picker found. Decomp: the resolver in readable PC C++ (`src/unit/unit_action_resolve.cpp` — step-out extents + 0.01, obstruction query refuses, 50 tries); the repo has no gather-action files. OpenAOK: a full analogue exists and is theirs — crew spots held (working positions + walkers' goals + still bodies about the job), crowded worker routed to the free spot, all-taken stands by outside the crew; `PlaceRound` rings for point goals. Workable design, not primary evidence.

Verdict: A stays witness-owed, B stays unread (next read: HD virtual implementations, needs the corpus restored or a fresh REA pass), C's original mechanism remains unfound in all four sources — openaok's design is adoptable only labelled as theirs. Nothing here changes the draft's open items.

## 2026-12-10 — Q6: no-jump + berry-ring inset (HD binary, then DE, then OSS)

Question (U39): a mover must never cross a standing body in one tick, and the seed-7 berry ring scatters where the game holds a tight ring. Is the overlap budget the measured inset alone, or inset plus stand-next-to-each-other? Order: HD binary first, DE second, OSS + published last. Installs read-only on this box (`Age2HD/AoK HD.exe` PE32 7.5 MB; `AoE2DE/AoE2DE_s.exe` PE32+ 72 MB); nothing written, no code copied.

- **HD (binary, read-only, verified on this box).** The exe carries the three log strings just now (`strings`): *"The waypoint outside the boundaries of where this's unit's radii (%.10f, %.10f) will go"*, *"TOLD TO PAUSE BY UNIT %d"*, *"Teleporting to exact waypoint"*. Prior reads stand: contact is box-vs-box inclusive (`FUN_00840830`, four `<=`, mover's query box grown by `+0x268`, object boxes from the radius quadruple at `+0x20+idx*4`); the inset is real but its formula is still unread (`+0x266` set → box shrunk on all four sides by `+0x268`; P3; writer unidentified). Arrival is a placement, not a step: `func_002699A0`/`func_002697C0` → `Method15(out_x, out_y)` — step out `ext_a + ext_b + 0.01` along a side, refuse any candidate whose obstruction query is non-zero, fifty tries (shape cited in `lib.rs:3401`). So the binary pairs the two halves: an inclusive contact predicate WITH a face-ordered seating procedure. Predicate alone still stacks corner races; seating alone on exact contact refuses the 164-raw brush and the one-tile gap (D306 trebuchet).
- **DE (exe, read-only, presence-and-shape).** `AoE2DE_s.exe` carries the `...Aoc\Source\Game\Map\PathingSystem.cpp` path, confirming the module the frontier reads came from. Prior reads stand: frontier bounds built from `+0x78/+0x7c` with a **−0.01 inset** (`0x1410790d1/14d`, the HD −0.01 twin); constants 0.5 / 2²² / −0.01 / 1.0 / 1e-7 / 4.0 / 7.5; 7500 budget consumer. Arrival shape landed as U31: fifty jittered face candidates, nearest-face-first, refusing held bodies and blocked tiles, no clearance fit test (face sits at clearance −200 by design); taking-volume A/B identical (41491 vs 41491). Gather-action margin ×0.95 per-site, walk exact (U34). So DE also pairs the two halves: a small measured inset on the bounds WITH fifty-tries face seating.
- **OSS (facts only).** openaok: hard standing boxes, `kPastStanding = 40`, `KeptApart` at 3/4 radii (a deliberate softness, not confirmation), ≤4 replans; "nobody standing is pushed, a walker bends its own step". Genie: stander holds a mesh rectangle while standing, removed the instant it moves; the only field ever written into a met body is the pause timer; `move_aside` fires for foundations, never for villager convergence. openage: no unit-unit layer; its RE docs + the wiki agree villagers/trade/fishing form no formation, and units inside one formation do not collide while it is established.
- **Published.** Manual p.65: same-type-nearby else idle (the wait half). FE forum + Klinger slide 9: "stop and repath around, no pushing"; overlap only inside formation.

**Seed-7 slivers (this box, `ruage-headless`, acceptance scene, seed 7).** Seated crews sit at the grown face: box-gap 0.69–0.74 against the 0.5 + 0.2 = 0.7 expectation (×0.95 margin → 0.69) — e.g. node 106 at tick 6000 holds four gatherers all at 0.70–0.71, min crew pair-apart 0.400 exactly, zero strictly-inside same-node pairs at ticks 6000/24000. The scatter is the unseated tail: tick 24000 shows Gather-tasked men at box-gaps 3.10, 2.96 (node 27), 1.26, 0.96 — standing or stranding tiles off the node, not a loose ring. So the ring predicate holds where seats land; what scatters is who never gets seated (queue/refusal path), which is the seat-as-goal half of this slice, not the face distance.

**Verdict for Q6 (evidence, not tuning): inset PLUS stand-next-to-each-other.** The overlap budget is the measured inset or zero — the face at mover+node radii exact, the ruled ×0.95 per-site margin (U34), the −0.01 frontier read — never a tuned constant. And the ring is face-adjacency seating — nearest-face-first, fifty tries refusing held bodies and blocked tiles, uniform across kinds — because the predicate without the seating still piles the corner race (measured 5,934 overlapped taking-pair ticks pre-seat, ADR 0024). The strict-`<` hold test beside the inclusive-`<=` touch trigger is consistent, not contradictory: touching is free, overlap is held, so seats land at exact contact — the tight ring. Still unread, kept open: the HD `+0x268` formula/writer, DE per-object verdict (U35), `+0x78` identity (filed as mover-radius inference).

## 2026-12-08 — mover meets stander: walk round + pause, never push, corridor stands

Question: moving villager meets standing villager — walk around, wait, touch/squeeze, or walk through? Corridor with no room? Order: DE first, HD second, OSS + published last. Full note: `/tmp/opencode-villager-collision-research.md` (scratch, not committed).

- **DE.** Genie `movement/walk.rs:89-92`: hit answers pause-the-met-unit (ally 0.1 s / other 0.5 s, U33 landed) or drop walked level so parent re-plans; only field ever written into a met body is the pause timer. `move_aside` fires only for a foundation placed over a unit, not villager convergence. Klinger talk slide 9: "stop and repath around, no pushing". Patch lineage: "Collide & Correct" displacement switched off 2023; villagers stopped stacking in same activity only in 2025 (update-153015). DE all-held/corridor fallback stays UNREAD.
- **HD (binary, read-only).** Stander with zero velocity inserted per-search as obstacle (`FUN_007f9d80`); box-vs-box touch counts (`FUN_00840830`); loser (higher id) told to pause (`TOLD TO PAUSE`, HD draw 0.25–1.5 s at `0x8a8107`, retired by U33 for DE band); no push/slide/clamp — radius-retraction result discarded (`0x8a7fe7`), setter clamps map border only. "Through" only via past rule (`createdAt >= lastMoveTime`) after a fresh-stamp re-plan (D320). Tie-break is handle `+0x8`, not arrival. Villager 0.2+0.2 = 0.4 tile fits side-by-side; knight 0.25+0.25 = full tile cannot.
- **OSS (facts only).** openaok: hard standing boxes + `kPastStanding = 40` soft penalty + `KeptApart` 3/4-radii + ≤4 replans; quote "nobody standing is pushed, a walker bends its own step". openage: no unit-unit layer; RE docs + wiki agree villagers never join formations. Genie DE shape matches HD (standers are mesh while standing, removed when moving).
- **Published.** Wiki Unit formation: villagers/fishing ships form none. Manual p.65: same-type-nearby else idle. FE forum: groups overlap only inside formation; stop/click/attack-move drops it. Verdict: **room → re-route round + bounded pause at contact; no-room corridor → stand/pause/re-plan loop (D131 never-overlaps); never push, never ghost.** Inconclusive kept open: HD route `+0x1a/+0x1b` writer, classifier `+0xF4`/`+0x16`, formation factor `+0x6c`, DE touching-tile inclusion.

## 2026-12-07 — arrival press rules: contact settling verified (HD), gather shape verified, move fallback open

Question from the 0018-amendment queue (sequential arrivals onto an occupied goal). Owner states: (R1) settlers keep the pair's own radii sum as variables; (R2) gatherers take the same source in search distance or wait. Verified rung by rung, read-only — installs `/app/AoE2DE/`, `/app/Age2HD/` present, never written; the `/app/ruage/...` binary paths in the ADRs are read-box paths, absent here. Full note with access dates: `/tmp/press-floor-sources.md` (scratch, not committed).

- **R1 VERIFY (HD/classic).** The box-vs-box read subtracts both radii per axis and touch collides (`FUN_00840830`, `compute_distance_sq`; `movement-in-the-binary.md` 2026-11-17): settling is at contact, distance-to-box, zero at range zero. DE fine resolution (touching-tile inclusion) stays UNREAD. Variables confirmed in-tree: villager 0.2, knight/cavalry 0.25 (`units.toml` ids 83/38/329) → pairs 0.4/0.45. Adjacent: openaok settles softer (0.75× keep-apart — a named deliberate difference, not confirmation); genie's pause walk and openage (no unit-unit layer) don't contradict.
- **R2 VERIFY shape.** Manual p.65 (same type nearby else idle) + no-taken-list read + same-kind re-target reports + LOS+5/30-test bounds + openaok `NextResource` mirror. Radius constant, kind test, tie-break all UNREAD — shape only, no constants claimed.
- **Fallback (every spot held) INCONCLUSIVE, kept open.** HD's target-done arm permits the pile at the ordered point while non-target overlaps answer pause/repath; DE gather all-held jams (0024); openaok waits a body's width out. No forced squeeze-in or forced hold found for move orders. Next reads that would close it: HD `+0x1a/+0x1b` writer, DE `0x141077870` dataflow, or a recording of N villagers to one spot (none exists).

Awareness of open-source AoE2 engines and tooling, on an adaptive schedule, without burning tokens
on projects that have not moved.

## The rule (D14 amendment)

The owner's rule, implemented against **upstream** activity rather than our own calendar — our
counters drift, and a missed tick would silently age the whole list:

| project last touched | look at it |
|---|---|
| within 2 days | every 2 days |
| within a week | weekly |
| quieter than a week | every 2 weeks |

Plus one override that matters more than the table: **a project is due the moment its head commit
changes**, whatever its idle time. That is how a project that has been quiet for a year and then
comes back to life is caught on the day it moves, rather than up to a fortnight later.

## How it runs

- `tools/prior_art/watch.py` holds the watchlist, queries GitHub for each repo's head commit, applies
  the rule, and prints **only** the projects that are due. Empty output is the normal case.
- Cron job `a10883e59b0a` runs the script daily at 09:00 UTC. The script's output is the gate: when
  it is empty the agent replies with one line and does nothing else.
- State (last head sha, last look) lives in `build/prior-art-state.json`, which is gitignored, so the
  watch cannot dirty the tree it is watching. A second state file,
  `build/prior-art-discovery.json`, dates the monthly **discovery sweep** and remembers which
  candidates have already been shown.
- `/opt/data/scripts/prior_art_watch.py` is a **shim** that runs the repo copy. It exists because the
  scheduler requires its scripts in its own directory; it must stay a shim or the two copies drift.

## 2026-12-05 — openaok: one AI sequencing fix inside a browser-build merge, no sim change

**`Zaydme/openaok`, 11 commits (`95cb8a05` → `3dc1c63e`), all 2026-12-05 (0d idle, due on head-move).**
Ten of the eleven are the Emscripten browser build merged as one branch: the game compiles to
WebAssembly and plays in a page from `web/package.py`-prepared data (`web/`, `src/hal/NetWeb.cpp`,
Emscripten CI in `.github/workflows/web.yml`), plus the platform fixes around it — a WebSocket-relay
lobby (`7909b02`), canvas scaling, Switch-style pad mapping on Android (`6db259a`), case-insensitive
Arial lookup (`d60c430`). One commit is engine-shaped: `c010099` — the computer player's boar hunt
now waits while the party is still cutting the killed boar's carcass (new `Cutting` guard in
`src/ai/Economy.cpp`, checking `Worker::target_resource` for a `Corpse` with `current_amount > 0`)
before it hunts another, with a new `BoarHuntCheck` fixture (Easy, Black Forest, seed 6, 6 minutes)
asserting the order and that Easy does not starve into resigning. Notably the determinism **GOLDEN
is unchanged** (`entities=1970 ticks=3000 hash=e3ee8d61ecf85d23`, identical at both shas), so the
sequencing fix moves no hashed state in the check's scenario — the new fixture pins the behaviour,
not the hash.

**Divergence: nothing new.** Their tick stays an ordered 60 Hz in 32.32 fixed point (their check
script states it outright); ours stays 20 Hz, seconds-not-ticks (D16). The browser/WebSocket-lobby
work is outside our platform plan (native Linux/Windows/macOS). No approach of theirs is better
than ours this week at any cost worth pricing.

**Study list: nothing this week.** The `Cutting` guard is ten lines and the rule it encodes
(hunters finish the carcass first) is one sentence; no hour of reading is owed.

**Never copy: nothing crossed.** MIT top-level licence, unchanged; the vendored
`third_party/genieutils` dat reader and the LGPL-2.1 decoder note in their README keep the same
standing as before — rules may be cited, code stays theirs.

**Open questions: none answered, no recorded decision changed.** U30 (AI and mod support after the
register empties) stays a direction, not a task; openaok's hunt-ordering fix is a data point for
it, nothing more.

## 2026-11-30 — the monthly sweep: eight candidates, one worth a watch, none an engine to adopt

No watched project was due: the gate checked all **15** at 09:00 and printed no project line, and
`build/prior-art-state.json` carries a 09:00 look for every one of them. What follows is the monthly **discovery**
sweep, which found **26** repositories the list has never held and printed the newest **8**. The other **18** were not
printed and were not marked seen, so they return next month rather than vanishing; the state file gained exactly the
eight keys below and nothing else.

- **`shellbear/aoe2-web`** — 5*, C++, **NOASSERTION**, created 2026-11-29, **4,805 KB**. A C++ reconstruction of the
  *program* of HD 5.8 built for the browser with Emscripten; its README says each function carries the address it has
  in the original. **The one worth watching**: that address-to-name map is what our Ghidra work builds by hand, and
  HD 5.8 is our exact target. The licence is unusable — `NOTICE.md` says not for commercial use, and there is no SPDX
  id — so it is a reading source only, never code; the browser target is not ours either.
- **`Vitrie32/wololoader`** — 0*, C, **MIT**, **3,840 KB**. A `version.dll` mod loader for HD **5.8** that adds civs
  from **id 35 up**, custom resources, Lua and an in-game Mods screen. It sits close to D17's question — what a content
  pack must be able to express — but it extends the original exe rather than a from-scratch engine. Second on the list.
- **`Dreamaker12313/OpenAok-HD`** — 1*, C++, **MIT**, **60,055 KB**. Not a new engine: GitHub's record shows it was
  created 2026-11-23 from `Dreamaker12313/OpenAok`, itself a fork of **`Zaydme/openaok`** (already watched), and its
  README is an Android touch front end over that engine. Watch upstream, not the port.
- The rest are tools, not engines: `198agk/AoE2DEModWorkshop` (0*, Python, a DE mod workshop, NOASSERTION),
  `thbrown/aoe2-de-random-elo` (7*, JS, a DE match picker), `ZetaTwo/aoe2-replay-packer` (3*, TS, a replay zip
  builder), `cberes/javascript-projects` (0*, GPL-3.0, unrelated exercises), `ExteriorForeman/aoe2-de-2026` (1*, no
  licence, reads as a listing page for a paid build).

**No U-number answered and no recorded decision changed**; the watchlist is unchanged until the owner rules on the
sweep.

## 2026-11-27 — a roster move between two teams, and the identity table's shared id 753

**`SiegeEngineers/aoc-reference-data`, one commit (`e39f3dec` -> `73717b3d`, titled "update", 2026-11-27 02:39 UTC),
`data/players.yaml` and `data/teams.json`, +8/-3.** Three roster edits: player **280 "Gabi"** moves from team
**41 "Gaberianss"** (left with two members, 594 and 647) to team **53 "DarkSidE"** (15); team **15 "Rulers of Rome"**
gains **679 "ThunderboltX"** and **772 "zankoku"** (19), and both rows gain a matching `team: 15`; and player
**592 "Nixishin"** gains one more `platforms.rl` id (`'19624025'`) — a Rocket League identity, not an AoE2 value.

Re-measured on the new head rather than carried over from 2026-11-17: **672 players**, 666 of them with an id;
**84 teams, ids 1-84 contiguous**; **287 rows carry `team:`**, two more than the last tick and exactly the two additions
above; **no row whose `team:` names a team that does not list it**, and **no id in a team list without a player entry**;
the duplicate-id set is still the same six — 681, 753, 756, 771, 774, 775. One of those six is now worth naming because
the roster makes it visible: **753 is "Thofou" (team 15) and "Gali" (team 53)**, so both team lists carry `753` and it
resolves to two people. Pre-existing, not introduced here, and the standing reason this repo is an identity source for
nothing.

**No engine axis and no game value.** The range is two roster files; nothing holding a unit, tech, civ, cost or HP is in
it, which is the only reason the repo is watched at all. Asset pipeline (D18), engine/content boundary (D17), tick model,
platform targets and licence are untouched: **no U-number answered, no recorded decision changed.**

## 2026-11-26 — a saved game hosted through the lobby: a 372-byte preset, and a slot found by name

**`aesaganda/aoe2-on-browser`, four commits, two of them merges (`3d5eb6d3` -> `35361665`), 4 files, +121/−22** — both
features belong to their harness, not to the game. PR #4 (`55c00872`) gives every browser a unique default player name
(`Player-1234`, kept in `localStorage`, `web/page.js:1106-1115`): an empty field made every client "Player", and the game
cannot tell two same-named players apart. PR #5 (`c7ce335b`) adds a `Host` button to each multiplayer save in the saves list
(`web/page.js:606-611`), carries the save's bare name through the invite URL and the relay's room record
(`tools/net/relay.py:135-140`, `:262-264`), and makes the DirectPlay stub answer the game's lobby preset request with a 372-byte
`AgePresetData` where it used to answer "not supported" (`src/linux/dplay_stub.c:79-96`, reply at `:107-109`).

**The facts about the original**, all AoC 1.0 (`age2_x1.exe`, addresses as cited in their comments):

- The lobby handshake is a `DPLMSG_GETPROPERTY` message; a restore reply carries `hr == DP_OK` and **exactly 0x174 bytes** of
  `AgePresetData`. The game copies it to `lobby+0x20` at `0x437AE6`, and `satisfyLobbyLaunchCriteria` (`0x437DE0`) calls
  `0x5D1DF0` with 1, `COMM_LOBBY_RESTORE_GAME`, when `m_bGameType` is 7 or 8 — restore is a **game type**, not a flag.
- The fields they fill, and their offsets: `m_bCivAvail[20]` at 0, `m_bGameType` at `0x15`, `m_sGameFilename[260]` at
  `0x17`, `m_bMapTypeAvail[37]` at `0x11B`, map size `0x141`, difficulty `0x143`, population as a u32 at `0x148`, then single
  bytes at `0x14D`, `0x167`, `0x169`, `0x16B`, `0x16D`, `0x16F`. The arithmetic agrees with the declared members
  (`0x17 + 0x104 = 0x11B`, `0x11B + 37 = 0x140`), which is the check that the list is a layout and not a dump of guesses.
- A filename without a backslash is resolved against the game's own save folder (`0x43D410`).
- The restore path closes its window unless the lobby's session carries `dwUser1 == 1` (`0x4377A8`, `lobby+0x198`); their
  relay sets it at `src/net/dplay_net.c:828-830`.
- A joining player's slot comes from the **first character of its long name**, as the Zone set it (`0x42D0C6` — "Bob" reads
  as slot 0 and is turned away). Because their relay has no Zone, it searches the save's header for the name instead:
  players 1–8 at `0x5D4 + 0xA0*n`, name first, in the first `0xE48` bytes (`src/net/dplay_net.c:170-186`).

**The last item looks portable and is not, which is why it is checked against our own files.** AoC's fixed `0xA0` slot is not
HD's shape. In `Age2HD/SaveGame/brit1.aoe2spgame` (VER 9.4, save version 12.5, `tools/savegame.py` and a raw dump of the
inflated bytes) the two name-carrying blocks sit **0x56 apart** — records at `0xa4` and `0xfa` — and each name is a
`0x0A600000|len` framed string, with a second framed string beside it ("Alfred the Great" beside "Promisory", "Lord Talbot"
beside the second "Promisory"; the AI personality, by position). So HD stores names as variable-length framed strings in
records of no fixed stride, and `0x5D4 + 0xA0*n` must not be carried into `tools/savegame.py`. Whether HD keeps any player
table at a fixed offset at all is **not known** and not claimed here.

**No engine axis.** No tick model, no determinism, no asset pipeline (D18), no content/engine boundary (D17). M24
(`docs/archive/research/dependency-tree.md:152`) is the network layer and is still marked "nothing" — no dependency, no cost. A preset struct
and a restore handshake change nothing in this tree. The reading worth keeping: **M24 would be cheaper than its "later" row
suggests**, because the original's lobby protocol on this path is one DirectPlay property message and 372 bytes of struct —
and that is not evidence that it is wanted.

**Licence: none at all, again** — stricter than GPL, since there is no right to copy, adapt or redistribute. The offsets above
are read as facts about a 2000 binary and are cited as such; no line crosses into `crates/`. The second reason stands too: a
shim derived from watching a proprietary executable is not a source of portable code even where a licence would permit it.

**U-numbers: none touched.** U12 is unmoved (a restore runs the same replay machinery; no new timing). U23 is not answered by
a lobby preset — `0x141` is the setup screen's map-size *choice*, while tile dimensions live in the exe's map generation, which
is where that row already points.

## 2026-11-24 — docs cleanup: the two decomp/engines become rung-2 sources

Owner note: `samuelcaldas/age-of-empires-2-decomp` + `Zaydme/openaok` can help decision-making. Recorded here so the live migration cites them correctly.

- **`samuelcaldas/age-of-empires-2-decomp`** (matching decomp, AoC 1.0c / AoK 2.0a / PS2 ELF, no licence — all rights reserved). Already used 2026-11-16 for the P11 zone layer (`docs/sources.md`, `docs/archive/research/pathfinding-conformance.md`: `src/zone/zone_spatial_pyramid_*.cpp`); silent on gather/work/speed (stubs, see 2026-11-17 section below). Addresses are **not HD 5.7**. Rule: read for shape, take numbers only from `AoK HD.exe` (`FUN_*`).
- **`Zaydme/openaok`** (MIT, from-scratch 1999 AoK, 32.32 fixed at **60 Hz**). Already on the watchlist and cited across U7/U18/mechanics. Design precedent (determinism, integer A*, AI interpreter, UI in `docs/archive/research/ui-from-openaok.md`), never GAME proof. Every cite must name the tick + version mismatch vs D16 20 Hz.

Both sit at rung 2 of the live hierarchy (below binary/dat/save, above folklore): UNVERIFIED until a `FUN_*`/dat/save cross-check promotes the row. Facts only, never code, never prose.

## 2026-11-23 — openage rebuilds its C++ traceback by hand: nothing to act on

**`SFTtech/openage`, 2 commits (`f6f87f9a` -> `738bfc6c`), PR #1836 merged 22 Nov, 2 files, +53/-34** — all of it in
`openage/cppinterface/exctranslate.pyx`. Python 3.13 made `_PyTraceback_Add` private, so the Cython bridge that raises C++
exceptions as Python ones had been dropping the C++ frames. The fix collects each frame as a
`(functionname, filename, lineno)` triple (`exctranslate.pyx:88`), then builds the traceback by hand — a code object from
`PyCode_NewEmpty` (`:55`), a frame from `PyFrame_New`, entries chained with `types.TracebackType` (`:155`) — and raises
`exc.with_traceback(tb)` (`:157`). The new test pins the throw site: `traceback.extract_tb` must contain
`exctranslate_tests.cpp` / `throw_foo` (`exctranslate_tests.pyx:83-92`).

- **No engine axis.** Not the content format (D18), not the content/engine boundary (D17), not the tick model, not the asset
  pipeline. Nothing in this tree moves; no U-number is touched.
- **The one transferable idea, for whenever a script VM lands.** An error crossing a language boundary must carry the far
  side's frames, or the traceback starts at the wrapper and the fault is unattributable. Their route also shows its cost:
  three CPython internals (`PyCode_NewEmpty`, `PyFrame_New`, `PyThreadState_Get`), so it must be re-made at every Python
  release. The lesson for us is to keep any FFI boundary thin, not to port this.

**Nothing actionable.** D13, D14, D17 and D18 are unaffected.

## 2026-11-22 — HD's own recordings step every ~79 ms and declare a checkpoint every 500 steps

**Two projects were due: `SFTtech/openage` moved (`4c04b6be` -> `f6f87f9a`), and `aesaganda/aoe2-on-browser` had never been
looked at.**

### aoe2-on-browser: the original's code, lifted — and the game's own sync checker as a harness

`aesaganda/aoe2-on-browser` (created 2026-11-18, ~30 commits in three days to `3d5eb6d3`) statically recompiles
*The Conquerors* 1.0 (`age2_x1.exe`, MSVC 6, 32-bit PE) to C with `pcrecomp` (MIT, submodule) plus a Win32/DirectDraw/
DirectSound shim, then to WebAssembly; menus, a game and multiplayer over a WebSocket relay run in a browser, and the same
lifted build plays natively on Linux. It **runs the original's code**, so it is not a second implementation and documents no
mechanics - but its *harness* is the useful part: a replay driven with `DONTIGNORESYNC` makes the game compare its own world
checksums and stop on a mismatch ("Out of sync replaying game...", string 9013, raised at `0x5FF53A` in `0x5FF180`), so "did
400 s of an AI game replay to the same world" is a pass/fail with nobody watching. They report **10 of 10** checksums
matching across a 403 s game recorded by the original under Wine and replayed by the lifted build, **4 of 4** the other way
round, and two deliberately corrupted controls that stopped where they should.

**What that implies about the original, checked against our own files.** Their note puts a sync op at "about 80 ms of game
time" and the 28-byte checksum block at "about every 40 s". Measured in our four HD 5.8 recordings with `tools/recordings.py`
(it already accumulated these numbers; nobody had looked at the distribution): the longest, `142146`, has **38,880 steps over
2,681.1 s**, per-step increment **median 79 ms, mean 79.14**, **98.6% inside 73-90**, **295 of 33,879 at exactly 150** (a
merged double step), **12.64 steps/s**. The meta block's second word is **500**, and the checksum blocks land **every 500
steps exactly** - first at 38,588 ms, then 76,081, 114,115 - i.e. **39.5 s**, which is their "about 40 s". The block's last
word is the accumulated step time to the millisecond (38,588); the word three before it is a checksum that changes every
block (98,225,359 -> 98,516,813 -> 98,451,015), and the word after that is a number that only grows (28,007 -> 28,447 ->
28,735) whose meaning is unread. The two short recordings (302 and 122 steps) carry no checksum block at all, which is what a
500-step interval predicts.

**What it means for U12.** The increment is **not a fixed quantum**: 73-90 continuously, with no integral multiple of 50 or
16 ms anywhere in it. The recording therefore does not carry "the tick rate" - it carries each step's ms, which is what a
replay needs precisely because the length varies. Two readings survive and the number cannot separate them: one turn per sync
op (the parsimonious one - 150 is exactly 2x75, a missed turn merged into the next), or several fixed turns per sync op
(which would put the quantum at an integer fraction, and the continuous spread argues against it). Unread either way, and
named: **the game speed these four were recorded at** - nothing in our tree parses that field, and U12's own 2026-11-07
caution says a wall-clock number taken at the wrong rung costs that factor. The register row now carries the measurement.

### openage: a multiplier needs somewhere to live

**`SFTtech/openage`, three commits and a merge (`4c04b6be` -> `f6f87f9a`, PR #1835 "converter-strict-numbers", merged
21 Nov, two of them authored 14 Nov), 10 files, +139/-25.** nyan - their content format - now separates `int` and `float`
**strictly**: an INT member rejects a non-integral value and no longer accepts `DIVIDE`, a FLOAT member holds floats and
refuses division by zero (`openage/nyan/nyan_structs.py:687-713`, `1031-1055`). Six members are retyped to float:
`Projectile.arc`, the `min_range`/`max_range` of the three ranged ability types, `AttributeSetting.{min,max,starting}_value`,
`ResourceAmount.amount` and `EntityContainer.slots` (`nyan_api_loader.py`, with the reference docs beside it).

**The defect is at the boundary, not in the operator table.** `libopenage/gamestate/entity_factory.cpp:196-197` now reads
`starting_value` with `get_float` and rounds once with `std::llround`, under the comment *"attribute settings are floats so
tech multipliers stay exact"*. Before it, a member declared `int` held a hit-point multiplier of 1.1 written by the converter
and read by a C++ consumer that asked for an int: content and engine disagreed about what the member was, exactly where a
tech's fraction crosses between them.

**No divergence - we were already where they now are.** Our pack types by meaning: `MultiplyAttribute { value: MaybeFixed }`
(`crates/data/src/techs.rs:151-156`) keeps 1.1 as an `f64` (`crates/data/src/lib.rs:172-183`), and health is
*adds first, then multiply, one round at the end* (`scaled_health`, `crates/sim/src/lib.rs:260-280`), which is the shape
openage just moved to. The one per-operation rounding in our tree is `multiply_class` on an attack/armour list
(`crates/sim/src/lib.rs:281-287`), an `i16` list the game itself stores as integers - unavoidable there. Nothing to port; the
study value is the shape of their two new test files (`openage/nyan/tests.py`, 34 lines, and
`openage/convert/processor/conversion/aoc/tests.py`, 59 lines), the first converter tests of their kind.

**Licence, and it is worse than GPL here.** openage is GPL-3.0, so nothing of theirs crosses. `aoe2-on-browser` ships **no
licence at all** (GitHub reports none), which is stricter than GPL: no right to copy, adapt or redistribute anything in it,
and its shim sources are derived from observation of a 2000 binary - a second reason not to. The one thing taken from it here
is a *technique* (drive a replay with the game's own checker on), and the numbers behind it were measured in our own files, so
nothing in this section depends on their code.

## 2026-11-18 — openage's `last_before` gave two answers to one question, and the hint chose which

**`SFTtech/openage`, two commits (`e3080121` -> `4c04b6be`, PR #1837, merged 17 Nov, authored 14 Nov), 2 files, +41/-4.**
`libopenage/curve/keyframe_container.h` documents two neighbouring questions: `last(t, hint)` is the last keyframe with
`time <= t`, `last_before(t, hint)` the last with `time < t` (lines 84-113). The second broke its own contract when the
hint pointed *before* `t`: it walked while `time <= t` and then stepped back one, landing on the last keyframe **at** `t`.
With a hint at or after `t` the other branch was already right, so **one query returned different keyframes depending on
where the caller had last stood** — a cached-position dependency, the shape of a replay divergence rather than of a slow
loop. The fix is two comparison operators; the test is 37 lines and asks the same five times from five hints
(`curve_types.cpp:87-115`: `ib`, `p0`, `p1`, `p2`, `ie`, and the old code answered `10` to `last_before(10, p0)` where
the new one answers `1`), plus four checks across a second container from both sides of the time (`:199-203`).

**What it would have cost a real caller.** The only in-file use is `sync(other, start)` (`:528`, `:551`):
`last_before(start, size())`, then `erase_after(at)`. Given a hint before `start`, a keyframe at exactly `start` would
have survived the erase meant to remove it — anything resynced to a clip or a position keeping one boundary keyframe.
Measured at this head: both call sites pass `size()`, and a repo-wide grep for `last_before` outside `libopenage/curve/` finds
**no caller at all**, so the defect was latent, not live.

**No divergence on our axes.** Asset pipeline (D18), engine/content boundary (D17), platform targets and licence are
untouched. The container lives inside the continuous keyframe time model that U12 records as "no fixed tick at all",
where ours is a discrete tick in which a body stands still or takes one whole step (D255); `crates/` has no keyframe
container, no interpolation and **no query that takes a hint** (grep, 2026-11-18: `hint` occurs only as
`std::hint::black_box`, in four bench and test files). Nothing to port, no U-number moved.

**The shape of the test is the thing worth keeping**, not the eight-line fix: one query, every hint, one answer. That is
a cheap net for exactly this class of bug, and it costs nothing to write the first time; it is not applied here today
because the grep above measured that we have no such query.

## 2026-11-17 — a streamer's live link, and the identity table's six duplicates still six

**`SiegeEngineers/aoc-reference-data`, one commit (`a53436be` → `e39f3dec`), `data/players.yaml` only, +2/−0.**
Player 280's entry gains a `youtube_live:` list holding the `/live` form of the same channel its `youtube` list already
names. The key is established, not new: **54 entries** carry it at this head and every value ends in `/live`. This is
roster upkeep of the kind the repo does most days; nothing that carries a published *game* value — unit, tech, civ, cost,
HP — moved.

Re-measured on the new head rather than assumed: **672 players**, and the duplicate-id set recorded on 2026-11-13 is
still the same six — 681, 753, 756, 771, 774, 775 — so that rule stands unchanged (not an identity source for those six,
fine for the published values we read it for). Nothing on an engine axis: asset pipeline (D18), engine/content boundary
(D17), tick model, platform and licence are untouched. No U-number answered, no recorded decision changed.

## 2026-11-16 — the trebuchet's transform is in our own dat, and the Housing action is not what houses do

**Two projects were due. `SFTtech/openage` moved two commits (`5f042b9c` → `e3080121`): `OrderedSet.intersection_update`
with an `OrderedSet` or a dict argument (`openage/util/ordered_set.py`, +10/−6, merge #1831) and one line of
`copying.md`. A util bug fix — nothing on the asset pipeline (D18), the engine/content boundary (D17), the time model or
the platform, and nothing to report beyond this sentence.**

**`librematch/genie` `18d3698f` → `6eb73570`, 13 commits on 15 Nov, 97 files, +5,761/−1,066 (AGPL-3.0, read only).** The
Unpack (`TRIBE_Action_Unpack`, type 0x7d) is ported whole: a class-51 unit walks to its target or its point
(`set_state(11)`, a quiet `MoveTo`) until it is within its range, then unpacks **where it stands** and works; the Pack is
installed from the trebuchet's work order (`UNIT_ORDER` slot 0x7e8, on a target out of its reach, or with none for a
computer's) and from the unit AI's move (slot 0x340, which installs a Pack with no target and **answers 0** so the AI keeps
the order it gave); the work command's Housing (`FUN_140aca4b0` case 0x7b) is ported; Build and Repair are constructed
before the install's deletion and started after it, and one without a target waits for work (`set_state(3)`) instead of
walking.

**T18's "fresh unknown" was my own error last run, and our dat answers it.** Last run recorded that the pack time "would be
50 s" and that `GenieDatParser` "exposes no pack field at all". Both are wrong, and the check is cheap — `GenieDatParser`
over our own `empires2_x2_p1.dat`, 0.62 s to parse:

| unit | `transform_unit_id` | first train location | `task_info.work_rate` |
|---|---|---|---|
| 42 `TREBU` (class 54) | **331** | 50 s, castle 82 | **4.5** |
| 331 `PTREB` (class 51) | **42** | 50 s, castle 82 | 4.5 |
| 479 `PMANG` (class 51) | 280 | 50 s, no location | 1.0 |

`transform_unit_id` is an `i16` of the building part from 5.7 (`GenieDatParser`
`sections/civilization/type_info/building_info.py:30`, between `head_unit_id` and `transform_sound_id`) — the same field a
gate uses, which is why it reads as "gate" on a first look at the structure. Our importer does not carry it
(`grep -rn 'transform' ruage-tools/genconfig` → 0 rows), so `config/gamedata/units.toml`'s 42 and 331 rows have the cost,
the HP and the attacks but no link, which is exactly why T18 read the relation as engine knowledge.

**The 50 is a budget, not a duration.** genie's timer runs *up* toward it by the unit's own work rate times the step's
seconds (`construction/pack/unit.rs`, `Unit::building_work`: `(work_rate_powerup + master.action_part().work_rate) *
dt.seconds()`), so a pack or unpack of a trebuchet is **50 / 4.5 = 11.1 s** — and our `TREBU` row already carries both
numbers (`train_time = 50`, `work_rate = 4.5`, `config/gamedata/units.toml:1144`). The stop keeps the share done as a
percentage of the budget (`+0x88a` on the action object, `PackProgress`, written by `FUN_14106fa60`), which is why an
interrupted pack resumes where it stopped instead of restarting.

**The route in is data, and it is asymmetric.** Scanning `dat.unit_data.tasks` (1,402 slots, **1,943 tasks**, 7 ms) finds
**five tasks of action type 0x7d (Unpack)** — on 331, 479 (`PMANG`), 729 (`HGOSP`), 730 (`HBNBP`) and 735, the packed
trebuchet's dead unit — and **no 0x7c (Pack) task at all**. So packed→unpacked is a *task* the task path installs (the port's
`unpack-install-sites`), and unpacked→packed is the work order and the AI's move. The 0x7d task on 331 is the live hook our engine lacks; nothing has to
be invented for it.

**U24: the Housing action is not how a house's five arrive, in either build.** Two attacks, both landing:

1. **No unit in our dat carries a 0x7b task** — 0 of those 1,943 — and genie's own commit `2620ee22` says the same of
   DE's build 158041: *"No master of build 158041's .dat holds a task of type 0x7b"*, its tests taking "a stand-in master
   273 of the house's kind and class". The work command installs a Housing only from such a task (`FUN_140aca4b0` case
   0x7b), so that path is dead in both builds, and the class's presence in HD's exe (last run's finding) is a class, not a
   mechanism.
2. **Its numbers cannot finish on a house.** `set_state(6)` starts the timer at the owner's attribute 62
   (`cAttributeBuildingHouseRate`; **20** at index 62 of the 211-value `resources` row of every playable civ in our dat) and
   subtracts `task_info.work_rate` × dt each update. Our `HOUS` rows (70, 463, 464, 465) are `work_rate` 0.0 — probed from
   the dat, not just read from the TOML — so the timer would stand at 20 forever. The port's own fixture work rate of 0.5
   was papering over precisely this.

What survives is the timing question and it is unchanged: whether the ceiling moves on the construction flag's tick. The
oracle test as written still settles it, and there is now a second thing for it to look at: index **65** of the civ row is
**5.0** for every playable civ (index 63 is 32000, index 64 is 0), which is the right shape for the per-house headroom and a
cap — unverified, and not to be treated as content until a recording says so.

**U18 and U22 stand, sha-pinned again.** `world/step.rs` (`b7153ee2`), `world/schedule.rs` (`e27a9958`),
`gathering/gather_search.rs` (`754c7d20`) and `gathering/closest_resource.rs` (`2161462d`) are the same blobs at both shas
across all 13 commits, so the order between objects and the resource-search contract are untouched.

**Licence.** genie is AGPL-3.0. The three files this batch adds or rewrites most — `construction/unpack/unit.rs` (458
lines), `construction/pack/install.rs` (237), `construction/pack/unit.rs` (492) — are the hazard shape again: they read as
"walk, then transform" and "count a timer down", and every routine in them is a named DE address. Nothing crosses. The
facts above are our own dat's fields and two arithmetic results, which is the difference between reading for a fact and
reading for a shape.

## 2026-11-16 — villagers, overlap and pushing: what three implementations and the game's own rule say

**The question.** The owner's ruling of 2026-11-16 - *"villagers push each other. What may never happen. Villager has to
reroute, never push the other villager away"* - plus D207's claim that the original's search drops **moving selection-mates**
so a group may walk over itself. The binary half of the answer is in `docs/archive/research/movement-in-the-binary.md` (the path ignore list,
read the same day). This section is the second and third rungs: the neighbouring implementations, then published sources.

**`Zaydme/openaok` (MIT; `95cb8a0`, read locally, nothing copied).** Every tick builds a per-tile `Traffic` index of
`Body{entity, x, y, radius, moving}`; a route then collects a "standing" list, skipping self, the order's target, **every body
whose `moving` flag is set**, and every member of the marching group (`src/ecs/Navigation.cpp:230`:
`if (b.entity == entity || b.entity == target || b.moving || Marches(b.entity)) continue;`) - each survivor becomes a box the
A\* may not touch. Standing bodies are hard obstacles; a crowd is a soft penalty (`kPastStanding = 40` per occupied tile, so
the route goes round a small crowd and through a large one), and bodies on tiles the route crossed are marked past. The step
is bent by `KeptApart`, but **on the walker's own candidate point only** - and it is a tolerance, not a clearance:

```
// How near two bodies may come, in parts of their radii together: a crowd
// overlaps a little, never stands one over another.
const Core::Fixed32 kKeepApart = Core::Fixed32(3) / Core::Fixed32(4);        src/ecs/systems/MovementSystem.cpp:127-129
```

Its own comment states the rule we are trying to recover: *"Units overlap a little as they do in the original: nobody standing
is pushed, and a walker bends its own step off the bodies about it (KeptApart)"* (`MovementSystem.cpp:243-247`). **No
cross-entity position write exists in `src/ecs`**; a blocked walker stops against the occupant or replans at most four times.

**`librematch/genie` (AGPL-3.0; read only, facts recorded, no code crosses).** Models the shipped obstruction manager: a
standing object with an obstruction record keeps a rectangle in the obstruction mesh, **refreshed while it is not moving and
removed the instant it moves** (`pathing/mod.rs:343-360`, `if moving == MoveState::Moving { ... mesh.remove(shape_id) }`), so a
standing unit is real geometry and a walking one is not in the mesh at all. On a hit, the walker either pauses the met unit -
`self.pauses.push((id, hit_pause(allied, movement_tuning)))` (`movement/walk.rs:92`; an ally 0.1 s, anyone else 0.5 s) written
straight into that unit's walked level (`objects/release.rs:209-223`, `level.pause_time = pause`) - or drops its own walked
level so the parent re-plans. **The only field ever written into a met body is that pause timer.** The one path that orders a
unit off its spot is `move_aside`, and it fires for a **building foundation placed over a unit**, not for villager convergence;
`movement_tuning.pushed` (0.25) is an overlap threshold, not a push.

**`SFTtech/openage`.** Does not answer it: the pathfinder's request carries grid, start, target and time and nothing about
occupancy (`libopenage/pathfinding/path.h:17-26`), cost fields are terrain-only, and `Position::set_position` appends a keyframe
to that entity's own curve (`libopenage/gamestate/component/internal/position.cpp:53-55`). Units are never obstacles to each
other, so nothing is displaced and nothing is exempted - *not applicable*, not *solved*. Its **reverse-engineering notes** do
answer the scope question, below.

**`SiegeEngineers/genie-rs`.** Not answered by this code: data-format crates, no movement or collision module at all.

**Published, and the two lines that decide the scope.** openage's formation notes
(`doc/reverse_engineering/game_mechanics/formations.md`, verified verbatim 2026-11-16):

- *"Units within the same formation don't collide with each other when the formation is established."* (line 206)
- *"Villagers, trade carts and fishing ships will not be part of any formation. If they are moved, they don't abide Pottinger's
  rules and will move to the target at their normal speed while each of them takes their own path."* (line 40)

The AoE2 wiki's formation article says the same (*"Fishing Ships and Villagers do not form up in the formation"*,
`ageofempires.fandom.com/wiki/Unit_formation`). The Forgotten Empires Meeting C++ 2025 talk states the rule we are copying -
*"Units bump into others, stop and repath around. No pushing allowed. Formations allow for some friendly overlap"* (slide 9) -
and says the pushy variant was tried in **Age of Mythology: Retold**, not retrofitted here (slide 11), while the official DE
notes show where displacement *does* live: **"Collide & Correct"**, which moves a standing unit out of a mover's way, was
switched off in 2023 for scattering units (`ageofempires.com/news/...hotfix-82587`), 2021's notes describe it moving livestock
off a path, and DE only stopped villagers stacking in the same activity in **2025**
(`.../update-153015`). Pushing is a **DE-era mechanism**, patched at, and not the classic lineage this project reproduces.

**What it changes here.** D207 read the mechanism correctly and applied it too widely. The exemption is the **formation**
(the mover's linked group), and villagers never join one; so in the original a box-selected crowd of villagers ordered to one
point blocks and repaths like any other pair. Our window submits a `WalkTo` for **every** selected id in one tick
(`crates/view/src/bin/window.rs:482-517`), which makes them all path-ignore units to each other - that is the overlap the owner
is seeing, and it is ours, not the game's. The fix is a **narrowing**: mates only for a formation/group that content or the
interface declares, none for villagers.

**Still open.** What fills the route's linked array (`+0x1a`/`+0x1b`) in HD's own code - the openage reading says the formation,
our binary read cannot name the writer, and neither can say whether HD's *group order* writes it for a villager-only selection.
A recording of two villagers sent to one spot settles it; none exists yet. The `isMoving` gate on `+0x2a0` also means the
exemption is evaluated **per tick**, so a stopped mate blocks and a walking one does not - D207's `Route.mates` is stamped at
order time and never re-tested, which is a second, quieter divergence.

**Licence.** genie is AGPL-3.0: read, quoted in fragments, nothing crosses. openaok is MIT, openage GPL-3.0 (its *docs* read
for facts). No code from any of them was copied.

## 2026-11-15 — genie ports the action list's install protocol, and two mechanics our install names that we do not model

**`librematch/genie`, 27 commits (`62831fa8` → `18d3698f`), 13-14 Nov, 154 files, +10,179/−2,762.** One subject, applied
to every action the port installs: **slot 0x808** (`World::set_only_action`) — delete the head, construct the new action,
start it, keep the head — which this batch routes the MoveTo (`movement/move_to/install.rs`, new, with 249 lines of
tests), the Enter (`garrison/install.rs`, moved out of `enter.rs`), the unload's Transport, the work command's Attack, the
unit AI's attack, the default task's start, and both actions below through. **Two actions it had not ported before:
`TRIBE_Action_Housing`** (`construction/housing/`, action type 0x7b) **and `TRIBE_Action_Pack`** (`construction/pack/`,
0x7c) — a trebuchet (class 54) packs into its packed master (class 51) with a timer that runs up to the pack time, a stop
that keeps the share done, and a transform that swaps the master and clears the list. **And the idle update**
(`objects/idle_update.rs`, `FUN_140a784a0`): every action below the head runs a body each tick that keeps its target and
second target current, so a list's queued work is not frozen behind the head. Plus `attack/restart.rs` →
`head_start.rs` (the Attack's start at the head, slot 0x28 with 1 from the add and 0 from a deletion), the Hunt's slot 9
walking to a point with no target, and clippy 1.100's lints.

**The names are in our own install, so both mechanics are 5.7's, not DE's.** `strings -a "Age2HD/AoK HD.exe"` carries
`TRIBE_Action_Housing`, `TRIBE_Action_Pack` and `TRIBE_Action_Unpack` (their `.?AV…@@` RTTI names), `housing-headroom`,
`amount-building-housing-rate`, `packed-trebuchet-class`, `unpacked-trebuchet-class` and `housing.wav`. The same dump holds
189 `amount-*` attribute names, which is a name list and not an id table: `amount-building-housing-rate` is the dump's
53rd while the port calls it attribute 62 — the strings date a mechanic, they do not number it.

**Housing, as the port states it:** a housing costs 50 wood out of the owner's attributes at its start, and gives it back
in its stop (every state) and in its destructor (while it is at work); at work its timer starts at attribute 62 and runs
down by the building's work rate each update, floored at half for a damaged building; when it runs out the building
**holds 5 headroom on itself** (`+0x310`) and **adds 5 to its owner's attribute 4**. So the ceiling is a stored counter fed
by a timed action, and the building is what holds its share — where `Sim::population_cap` derives it instead, summing
finished buildings (`crates/sim/src/lib.rs:2909`) against content's `house_population = 5`
(`config/economy.toml:320`), so a house's five arrive on the tick its construction flag clears and nothing holds them. The
port's own fixture then spoils the tidy reading: its house master is given `work_rate: WorkRate::new(0.5)` with the
comment **"the `.dat`'s is 0, which no update would run down"**, and our HD row agrees (`HOUS`, `units.toml:1897`,
`work_rate = 0.0`). Which routine grants the five, and whether there is a delay after the build finishes, is therefore
unread in both builds — U24, and the oracle answers it cheaper than any port would. The 50 is not a house's price either
(HD's house is `costs = [[1, 25]]`).

**The trebuchet is a live defect here, not a divergence.** We train `trebuchet_packed` = 331 from the castle
(`config/economy.toml:202,271`); 331 (`units.toml:8890`, class 51) carries `attacks = []` and `speed = 0.8`, while the
unpacked `TREBU` 42 (`units.toml:1144`, class 54) carries 250 vs buildings and `speed = 0.0`. Nothing in `crates/` turns
one into the other — no Pack, no Unpack, no master transform — so a trebuchet in this engine walks and can never fire.
Filed as T18. DE's own pack time is "the train time of its first train location", which in our data would be 50 s for
either id: that number cannot be HD's (a trebuchet packs in seconds), and the parser exposes class 54 and no pack-time
field at all, so HD's pack time is a fresh unknown behind the same mask as U15's build time.

**U18 and U22 both stand, pinned by sha rather than by absence from a lossy file list.** `world/step.rs` (`b7153ee2`),
`world/schedule.rs` (`e27a9958`), `gathering/gather_search.rs` (`754c7d20`) and `gathering/closest_resource.rs`
(`2161462d`) are byte-identical at both shas across all 27 commits. What the batch *does* add is a strengthening inside one
object: every install of an action in this port is now a delete-and-start at the head of the list, so an action installed
during a unit's step begins in that same step — the live sequence is established across the whole action vocabulary, and
the order *between* objects is still DE's and still unread.

**Never copy.** genie is AGPL-3.0. `construction/housing/unit.rs` is the hazard shape again: ~200 lines that read as
"just the work rate with a damage floor and one add", a port of `FUN_140ac2a10`; `construction/pack/unit.rs` is the same
for `FUN_140ad69d0`. Both are small functions. Derive from HD's exe and a behavioural test, or write the rule from our own
statement of it; do not translate the files.

**Two of my own errors, reported.** (1) I read `HousingTuning::cost = 50` as a house's price and went looking for a
50-wood house in 5.7; the house is 25 wood, so the constant belongs to whatever the install site charges, not to `HOUS`.
(2) I briefly read the `amount-*` strings dump as an id table; it is not one, at position 53 against id 62.

## 2026-11-14 — genie's action deletions and the gate U22 was missing; two fixes in openage; openaok packages

**`librematch/genie`, 42 commits (`f2d321e6` → `62831fa8`), 11-13 Nov, 208 files, ~12,700 lines added.**
Two subjects: the **G-06 test batch** (the building update and gates, gathering, the ownership change,
the work tasks, the town bell's commands, the release, the unit AI's order slots — a new `tests.rs`
beside each port) and the **action list's deletions**, which stopped being "not ported" and became a
subsystem of their own: `World::delete_actions` (`FUN_140a98620`), `World::set_only_action` (slot 0x808,
`FUN_14106e990`), and `objects/teardown.rs`'s `NextHead` and `admit`.

**The one tick fact, and where it stops.** A deleted head whose list still holds another action, on a
unit below state 3, **restarts that action at once** (slot 0x28 with 0) *on the unit's step*; an action
added after an install is the other argument (1). So the sequence inside one object is live, not
deferred to the next tick. That is evidence for the "sequence, not snapshot" reading of U18 **inside one
object only**: `world/step.rs` and `world/schedule.rs` are absent from all 42 commits, so the order
*between* objects stands exactly where 2026-11-05 left it.

**U22 gains the gate its contract was missing.** `gathering/closest_resource/tests.rs` (new) states
`FUN_140c49760` from a drop site (`0x140c49d17`): the footprint-seeded pass at the **site's sight + 10**
runs only where the site's tile lies **in the gatherer's zone** (`FUN_14118eea0` against `FUN_1411958c0`)
or the site is a **dock or a port** (masters 45 and 2172, the build layer's new `SEARCH_FROM_FOOTPRINT`
role); otherwise the search starts from the **site's tile alone** at the **gatherer's sight + 5**, with
**no second pass from the unit**. And the unit AI's own search **passes over its current target**
(`+0x48`). The recorded contract — "a first pass from the footprint … then the unit's own pass at
LOS + 5" — described the dock/zone branch and made the fallback sound like the sequence.

**The population peak is held after all: the 2026-11-12 sentence above needs this correction.**
`a8b51dc6` gives `Player::population_peak` (`+0x6fc`, not saved). `add_attribute` raises it when
attribute 11's new value is above it (`COMISS`/`JBE`, so a NaN and an equal value leave it), the load
sets it to the population as loaded (`FUN_14163e970`), a new player's is 0. What still stands is that
**no simulation rule reads it**: the only readers are the platform's statistics routines
(`FUN_140e402e0`, `FUN_140d9fca0`). "Genie does not hold it" is false now; "nothing in the sim reads
it" was and remains true.

**A produced unit's placement is now specified whole.** `production/spawn/closest_spot.rs` (new,
`FUN_1411c52f0`): the square about the building at its x radius + the unit's + the tuning gap, walked
side by side (bottom from the left, right from the top, top from the right, left from the bottom) in
steps of the unit's x radius, at least **0.1**, each point sorted by squared distance from the goal and
the first free one taken. The goal is the gather point unless it names the building itself, else the
building unit AI's queue front, else the gather point's own point.

**`SFTtech/openage`, 8 commits (`6d147f48` → `5f042b9c`), 12-14 Nov — four fixes, no design change.**

- `Grid`'s constructor read `sectors.at(0)` from the parameter after moving it into `this->sectors`; it
  now reads `this->sectors.at(0)`. The sector size the pather takes was a moved-from read — undefined
  behaviour, not merely a wrong number.
- `ConcurrentQueue::pop()` took a `scoped_lock` and then called `front()`, which waited on the same
  mutex; one predicate wait under one lock now. A deadlock, fixed.
- Paths cross the C++/Python boundary as `str` (new `openage/util/fslike/cpp_tests.pyx`), and
  `GameSimulation` re-attaches a renderer that arrived before the game existed.
- **Still no fixed tick**; U12 is untouched here, and so is U7's algorithm question — a bug in the
  pather's sector grid, not a new pather.

**`Zaydme/openaok`, 2 commits (`73b6f067` → `95cb8a05`), 14 Nov — packaging.** `--no-sound` and
`--no-movies` leave the audio and the movies out and the manifest lists only what is present; a chosen
folder replaces the previous copy; `extract_hotkeys.py` treats a truncated `EMPIRES2.EXE` (the SafeDisc
loader) as "no hotkeys" instead of failing the data's preparation. Their install is already a broad one
(1999 CD, HD, Android/iOS/Switch); the posture is the one D22 implies — an optional file's absence
degrades a feature, it does not stop the build.

**Nothing on our axes from openage or openaok. One licence line:** genie is AGPL-3.0 and this week's
`closest_spot.rs` is the kind of self-contained ~130-line routine that invites "it is only a small
function" thinking. It is a port of `FUN_1411c52f0`; rewrite it from the exe and a test of ours, or
derive it, never translate the file.

## 2026-11-13 — a roster renumbering, measured consistent; and the identity table's duplicates are six

**`SiegeEngineers/aoc-reference-data`, one commit (`6d99a1fc` → `a53436be`): `data/players.yaml` and
`data/teams.json` only.** The commit moves team **74 "Vikingos Nómadas"** (players 292, 459, 542) to
**id 47**, renumbers every team from 47 to 73 up by one, and rewrites the `team:` field of 82 players
to follow. Nothing in the repo that carries a published *game* value — unit, tech, civ — moved; this
is the identity tables, twice.

Checked on the new head instead of assumed: **84 teams with ids 1–84 contiguous; 285 `team:`
references on players, none dangling; every team member id resolves to a player entry.** The
renumbering is internally consistent, and the collision defect noted last time (an appended team
reusing an id) is not repeated here.

**The duplicate ids are six, not the one named on 2026-11-11:** 681 (Faith2Adventure, ALBO), 753
(Thofou, Gali), 756 (Faneth, keenov), 771 (CC, DongHaiDi), 774 (VoNDutcH, Zenta), 775 (BingBing,
Gengar). That is a measurement of the whole file, not a defect this commit introduced — its
`players.yaml` diff touches `team:` lines and nothing else, so all six predate it. The rule stands and
widens: this file is not an identity source for those six, and it remains usable for the published
values we read it for, which did not move. A renumbering also changes what every cached team id
*means* — if we ever key off one, re-read it rather than remember it.

Nothing here is on an engine axis; no test bears on this tick.

## 2026-11-12 — plumbing on both sides; one lesson, and three numbers that are not ours to adopt

**`librematch/genie`, 15 commits (`2cac47b3` → `f2d321e6`), 10-11 Nov, all `genie-core` porting.** The
week's subject is a **treaty monitor**: `WorldStep::Treaty` joins `world/schedule.rs` between
`LastRandoms` and `Vision` (the last two steps of `World::update`), and diplomacy's relation-1 and
relation-4 tests ask it (`task_finder/mod.rs`'s `allied`, `FUN_141663dc0`, with a new
`allied_player` for the null case). Beside it: placement's slot 0x50 now measures by the call's
*size* radii (+0x5d8/+0x5dc) or its *clearance* radii (+0x5fc/+0x600), gated by a new
`Footprint::has_radii` (`!(rx <= 0.0 && ry <= 0.0)`, so a NaN counts as having radii) and passing over
units that are in motion; and the attribute store (`FUN_1416674b0`) is whole — a computer player's
resource set above 0 puts aside `share x value` as **escrow**, attribute 262 names the player's
civilisation-name override string, and attribute 11's population peak has **no simulation reader at
all**: its only readers are the platform's statistics routines, so genie does not hold it (`75126697`). *(Superseded 2026-11-14: `a8b51dc6` holds it as
`Player::population_peak`; the simulation still does not read it.)*

**U18 is unchanged again.** The only order that moved is *world* level — one step appended between
`LastRandoms` and `Vision`. `world/step.rs`'s diff is plumbing a `treaty` reference through `Step`, and
nothing in the per-object sequence, nor in `file_step`'s swap-remove rule, changed. The finding — a unit
killed earlier in the tick does not swing later in it — still stands, and still rests on DE 158041.

**`yanfengliu/aoe2`, 32 commits (28 non-merge, `2502de9e` → `7b400d0b`), ~12,200 lines added**, on
three subjects, none of them ours to adopt:

- **the render projection's cost** (work 150). Their render state is one list with **one entity per map
  cell — 14,400 on a DE Tiny map** — sorted in full on every tick and walked whole on every drawn frame.
  Rank 1 keeps the terrain cells' sorted block until one of them changes and hands the list out as two
  halves through a `WeakMap` side table (`src/game/simulation/projectedEntityLists.ts`), so every
  existing reader still reads one array in one order. Measured on retained DE Tiny saves:
  `getRenderState` **4.8-5.9 ms a tick → 1.6-2.0**, and the rows it touches **2.8-3.0 → 0.4-0.6 ms** on
  a frame between ticks. Their plan also carries the standing numbers: DE Tiny's late live tick
  **48.3 → 11.4 ms** after the earlier cut, and DE Tiny still draws **22-26 fps** where today's map
  draws 51-60.
- **DE's HUD and menu** (work 148): captions, help text, layout. Text.
- **the computer's builder** (work 152, shipped as v0.3.281): the crew is chosen **after** the site, by
  shortest walk (`src/game/simulation/bridge/siteBuilderWalk.ts`), because the old rule took the first
  villager in entity order; over three matches it passed over a nearer villager on **225 of 259**
  orders, and one House went to a woodcutter 56 cells away on foot while six villagers stood on the
  site's own approach cell. Their spec also fixes the other half of the same class: **which** cell
  beside a footprint a builder walks to must be ordered by distance (`approachOrdering.ts`, Chebyshev
  from the builder, ties by straight-line then x/y), because enumeration order sent a villager round to
  the far edge — **22 s** before the first hammer blow.

**Divergence, and where we are already level.** On the builder's approach cell we are level with them
and a little ahead: `approach_footprint` (`crates/sim/src/world/sites.rs`) already sorts the
footprint's outer-ring candidates by squared distance from the builder with `(x, y)` as the tie-break,
landed in `3e3e8f1` (D183/D185) — same idea, one dimension stronger than Chebyshev, and written for our
own reason (two builders sent to one site otherwise stand on one tile). Their measured cost of *not*
having it (22 s) is now a priced reason to keep ours. On the crew choice there is nothing to adopt at
all: our opponent is a fixed command list that names its villager (D15), so "which villager does the AI
send" is a question our engine never asks.

**Do not cite their farm census.** `playerHitCensus`'s new eaten-farm rule counts a farm as eaten when
removing it takes no more food than its farmers could carry away in one swing, and one commit justifies
the bound with "17 farmers, 2 food" on one farm. That is their AI on their replica, which has no worker
cap; it is **not** evidence about the game, and must not be read against our farm-worker question
(U22's caution about `ClosestObject`'s cap). Exactly the trap that "their prose errs where their ids do
not" exists for.

**Study list.** `crates/engine/genie-core/src/construction/build/more_work.rs` (~30 lines, 2026-11-11):
once a site completes, the builder searches for more work within the **building's** line of sight
clamped into DE's tuning — `GatherSearchTuning::reach_floor` 4.0 and `reach_cap` 20 (build 158041's
`DAT_142eb0f48` and `DAT_142e7f38c`), a NaN line of sight passing both compares. Our villager simply
goes idle when a site is up; the game asks a 4-to-20-tile question centred on the *building*. An hour
when idle-builder behaviour is next touched, not before. Second, `siteBuilderWalk.ts`'s lazy flood — one
breadth-first search kept and resumed per site, invalidated by a structural revision counter, a few
dozen cell reads when somebody stands near — is the shape our share pass and `nearest_drop_site` will
want for U22.

**Licence.** Nothing moved: genie is AGPL-3.0, `more_work.rs` is a port of a DE routine, and nothing
crosses. A clamp of a line of sight into a 4..20 band is a **fact about the game's data**, not code —
that is the distinction to hold, and "it is only a clamp" is still a sentence about their file, not
ours.

**Open questions.**
- **U18**: no change, above.
- **U22**: a caution, not an answer. Their search reach is a **tuned** quantity with a floor and a cap
  (4 and 20), which is why three LOS-derived reaches coexist in one codebase — unit LOS + 5, drop-site
  LOS + 10, building LOS clamped 4..20. Before the LOS + 5 contract is written as a literal `+ 5`,
  check whether 5 is the floor of a tuned reach rather than an addition. The contract read from
  `gather_search.rs` is not contradicted; the arithmetic's *shape* is in doubt.
- **U23**: DE Tiny is **120 x 120 = 14,400 cells**, stated twice independently (their plan and the test
  helper `tests/helpers/deTinySizedWorld.ts`). It corroborates DE's 120 floor (`I/scaling.inc`) on the
  DE side only; 5.7's own sides are still unread, and nothing changes here.
- **Builder counts**: they re-read DE's `up-assign-builders` (init.per 935-1116 by difficulty, the
  House's at 2065-2085; buildings.per 346, 860, 1569, 8673-8870) and DE's one ordering rule (init.per
  3029-3068: with two or more Town Centres pending, each pending foundation under 4 builders takes the
  villagers not already building, within 16 tiles and in its map zone, nearest first, until it has 4).
  We already hold `up-assign-builders` from HD's `General Rules.per` (market 3, blacksmith 2, house 2,
  monastery 3, university 3, town-centre foundation 6) — `docs/next-step.md`'s 2026-10-30 compact.
  DE's "until it has 4" on a *pending* foundation sits beside our recorded 6 and is neither the same
  rule nor necessarily the same version: recorded, not reconciled.
- D13, D14, D17, D18 unchanged.

## 2026-10-30 — the watch now discovers, not only diffs

Owner decision: `yanfengliu/aoe2` joins the list, and the gate gains a monthly **discovery sweep**.
The reason is the shape of the old tool, not a new interest: a closed list of twelve can only ever
answer "did a project we already know about move?", so "no new relevant project" was an artefact of
the list rather than a finding. A keyword sweep found a peer project the list had never heard of.

**The sweep.** Once every 30 days the gate queries GitHub's search API (`aoe2 engine`,
`"age of empires" engine`, `age of empires ii reimplementation`, `topic:aoe2`,
`aoe2 deterministic simulation`) and prints what it finds as `DISCOVERY` lines: candidates for the
owner to judge, never report material. Its state is `build/prior-art-discovery.json` (gitignored),
and it advances **only on a complete sweep** — one dead query is named on stderr as
`DISCOVERY FAILURE` and fails the run, exactly as a failed `head_commit` does, so a rate-limited
sweep can never pass as a quiet month. The search endpoint is a separate rate-limit bucket from the
per-repo commit reads (10/min unauth against 60/hour), so the sweep cannot starve the gate.

**What it filters, and why the filters are shaped that way.** Forks, archived repos, repos with no
description (nothing to judge), repos untouched for 90 days, curated lists, SEO drill pages, and our
own account. The query set searches names, descriptions and topics only: measured against live data,
adding `readme` took the candidate list from 35 to 57 without finding one extra project worth
watching — the extra 22 were a "point Claude at any game" mod pack, decompilation directories, a
starred-repos mirror and an emulator.

**Only what was printed is remembered.** The report is capped at eight candidates a month, and the
cap deliberately bites: candidates beyond it are *not* marked seen, so they surface next month rather
than vanishing. The first draft marked everything seen and would have discarded the overflow
permanently.

**Test-first, and what the tests caught.** 45 tests; every behaviour above was watched failing
first. Three defects were found reviewing the change rather than by running it: the overflow bug
above; a description containing a tab or newline forging a column (descriptions come from strangers'
repositories, so their whitespace is flattened); and equal push times reordering the report between
runs (ties now break by name). A fourth was found by the suite itself — the pre-existing
`GateTests`/`FailureTests`/`MixedRunTests` classes call `main()`, so the new sweep made the test
suite a real GitHub client, which showed up as a 7-second run and a written state file. Every class
that runs `main()` now isolates the discovery state and injects a search stub.

**A pre-existing rot fixed on the way.** `test_unchanged_within_interval_is_silent` failed on
2026-10-30 for reasons that had nothing to do with this change: it pinned `NOW = 2026-10-27` in the
test while the gate read the wall clock, so a project "looked at six hours ago" was three days old
and correctly due. `main()` now takes an injectable clock (`main(now=...)`), and the suite pins it.

**What the sweep found on its first real run.** 31 candidates, none of them a rival engine — replay
analysers, a Lua scenario tool, a DE patch reverter, a rating chart. The engine-shaped project it was
built to find was already found by hand the same day; from here on it is the list's job.

## What is watched

Reference engine:
- `SFTtech/openage` — the asset pipeline (D18), the engine/content split, and a determinism posture
  that is a contrast rather than a model.

Deterministic reimplementation and formats:
- `librematch/genie` — active; format readers and a DE-targeting deterministic implementation (D13).
- `Zaydme/openaok` — from-scratch AoK (1999) engine, C++20/SDL2/EnTT, MIT; fixed 16 ms tick, its own pathers, reads `EMPIRES2.DAT` at `VER 5.7`. The nearest sibling to this project, and the one that answers questions about our own dat version.
- `yanfengliu/aoe2` — TypeScript replica on its own sibling engine `yanfengliu/civ-engine` ("AI-native,
  civ-scale simulation"); MIT, and **original art by choice** — no AoE assets — which makes it the
  only watched project working D18's problem from the far side. Ships `design/spec-final.md` as its
  rules target, a coverage figure derived from its own test suite, and an LLM-vs-AI playtest loop
  with a recorded findings log. Came in by the discovery sweep's first principle: it was not on any
  list before 2026-10-30.

Dat modelling we depend on:
- `SiegeEngineers/genie-rs` — **dormant since November 2022**, so it will not answer U15 or U17; kept
  on the list because it is still the cleanest crate-level model of the format.
- `SiegeEngineers/genieutils-py` — an independent reading of the same format.

Asset pipeline (D18):
- `SiegeEngineers/sld-extractor` — DE sprite extraction.
- `SiegeEngineers/WololoKingdoms` — HD-era file conversion (what changes between HD and DE).

Published-value cross-checks for open questions:
- `SiegeEngineers/aoc-reference-data` — updated most days.
- `SiegeEngineers/halfon`, `SiegeEngineers/aoe2techTree` — unit/building/tech references.

Later steps:
- `SiegeEngineers/rms-check`, `SiegeEngineers/rms-doc` — the random map script language.
- `aesaganda/aoe2-on-browser` — **watched for its method, not its code.** The Conquerors (2000, `age2_x1.exe`)
  statically recompiled x86→C by `pcrecomp` (MIT), with a Win32/DirectX shim, a native Linux build and a WebAssembly
  build; four phases done, multiplayer over a WebSocket relay. **The part that matters to us:** its oracle is the
  recording, not a person — an AoC recording carries a world checksum about every 40 s of game time, a replay compares
  each against its own world, and their harness (`tools/oracle/replay_check.sh`) drives the menus under gdb and exits
  0/1/2 on in-sync/out-of-sync/inconclusive. Their claim is 10/10 checksums matching on a 403 s game, both directions.
  That is the *shape* of the certificate D87 left open, and the `pcrecomp` route is the one mechanical alternative to
  reading HD by hand if a `needs-oracle` row ever has to be settled. Licence: **none stated** — all rights reserved, so
  read for facts and never lift code (same rule as genie, strictly applied). Targets AoC, not HD 5.7.2: rules transfer,
  balance values do not.
- `Divy1211/AoE2DE_UGC_Guide` — RM scripting and data modding, and it states it covers older versions.
  The only candidate from the first discovery sweep (2026-10-31) worth adding: the rest were replay
  viewers, a LAN server, an iPad port and a rating chart.

## What a report must contain

1. **What changed**, one sentence per commit or release.
2. **Divergence**, on the axes that matter: asset pipeline and format (D18), engine/content boundary
   (D17), determinism and tick model, platform targets, language and build, licence. A better
   approach than ours is reported as better, with the cost of adopting it.
3. **Study list**, with pointers specific enough to open.
4. **Never copy** — GPL-3.0 sources are read for ideas; nothing crosses into `crates/`.
5. **Open questions** — any U-number a source now answers.

## The relevance filter

The long-term plan: an open-source engine for **Linux, Windows and possibly macOS**, keeping the Age
of Empires II feel and dynamics, running initially on the original assets and ready for original
ones. A project outside that (a different kind of game, unusable licence, graphics-only toolkit) is
reported only if it teaches something usable anyway — and then the divergence is stated, not implied.

## 2026-10-27 — the watch tool was missing, and now it is not

The daily job failed with `FileNotFoundError: tools/prior_art/watch.py`. The script had never been
committed, and the working copy was gone, so the shim could only fail. Two runs were spent surveying
by hand with state that could not advance.

Fixed, and the fix is the point:

- `tools/prior_art/watch.py` is committed, with `tools/prior_art/test_watch.py` (16 tests; `python3
  -m unittest discover -s tools/prior_art`). The failure mode of a watch is **silence**, so the
  tests pin what "due" means rather than what the code looks like: never-looked, head-moved,
  interval-expired, and the quiet case.
- A failed fetch now **fails the run** (exit 1, `WATCH FAILURE <repo>` on stderr) even when other
  projects are due. Before that, one failed repo was hidden by one due repo — the exact shape of
  silence this tool exists to avoid.
- A failed fetch does **not** advance that project's state, so the next run tries again.
- An unreadable or naive timestamp makes a project due, not cold.
- State keeps `previous_sha` beside `sha`, so a look can always diff against the sha the last
  report saw.
- `Zaydme/openaok` joined the list; it is the only other project reading the same 5.7 dat.

State still advances when the script fetches, not when the report is written. That is a deliberate
trade: if a run dies between the two, the project goes quiet for at most its interval instead of
being reported twice a day. The alternative — ack-on-report — makes a forgotten ack repeat forever,
which is noisier but no safer.

## 2026-10-27 (second pass) — the effect kinds, named twice and confirmed in our own data

All twelve heads are the shas the last look recorded, so nothing was diffed this pass. What follows
came from reading those heads, and one of them answered three open questions.

**Two independent implementations name the same kind table.** `librematch/genie` (DE, AGPL-3.0)
`crates/engine/genie-core/src/technology/effect/mod.rs` has `Kind::SET 0, RESOURCE 1, ENABLE 2,
UPGRADE 3, ADD 4, MULTIPLY 5, RESOURCE_MULTIPLY 6, SPAWN 7, TECH 8`, and `TECH_COST = 0x65` (101),
`TECH_DISABLE = 0x66` (102), `TECH_TIME = 0x67` (103). `Zaydme/openaok` (AoK 1999, MIT)
`src/core/Rules.h:330` names 0–6 and 101–103 identically, and `src/ecs/Effects.cpp` gives the field
roles: `SetAttribute/AddAttribute/MultiplyAttribute` (a=unit, c=attribute, d=value), `EnableUnit`
(a=unit, b=1 on / 0 off), `Resource` (a=resource, b=0 set / 1 add, d=value), `TechCost` (a=tech,
b=resource, c=0 set / 1 add, d=amount), `TechTime` (a=tech), `DisableTech` (d=tech id).

**Our data confirms it without either repo.** Across the 97 kind-101 commands in
`config/gamedata/effects.toml`, `b` takes only 0, 1, 2 and 3 (37/17/1/42 — exactly the four
resources), `c` only 0 or 1 (58/39), and `d` is an amount, including negatives. The effects holding
them are the ones whose published behaviour is cheaper technologies: effect 10 "Lombards Technology
Tree" prices Feudal/Castle/Imperial at 425/680/850 food and then *adds* −200/−157/−250; effect 5
"Magyars Technology Tree" zeroes 67/68/75; effect 3710's `[101, 197, 0, 0, 0.0]` is a free tech.

**U16 closes.** Kind 101 is a tech cost and its `a` is a **tech id**. The census's "84 present in
both tables" is made of techs that happen to share an id with a unit (202 = double-bit axe, and a
unit id); no unit reading survives, because enabling a unit is kind 2. `Meaning::AmbiguousId` should
become a tech reference — test-first, in `crates/data`, against effect 10's five age prices and
effect 5's three zeros.

**U2's open kinds are answered**, subject to the same test: 0 set attribute · 2 enable unit ·
6 multiply resource · 101 tech cost · 102 disable tech (`d` = tech id, which matches U13's finding
independently) · 103 tech time. Kind 3 = upgrade unit and 4/5 = add/multiply attribute were already
pinned, so every kind our data uses is now named.

**New, and not in any U-row: the tens digit is the party.** genie's `Party::of_block(c.kind / 10)`
maps 0 to the player, 1 to mutual allies, 2 to mutual enemies, 3 to neutrals, 4 to Gaia. Our data
confirms it in place: the effect at `effects.toml:3770` carries `[11, 50, 1, -1, 1.0]` beside
`[1, 50, 1, -1, 1.0]` — the same grant to self and allies; `:3656`'s `[15, 82, -1, 13, 1.25]` is a
team-wide gather bonus; `:4028`'s `[11, 3, 1, 13, 500.0]` gives allies 500 gold. So kinds 10–49 are
the six base kinds retargeted at another party. openaok does not implement this at all
(`Effects.cpp`'s `default: break`), so the decoding is genie's, from the DE binary; our data is the
independent check.

**Gap this exposes.** 97 kind-101 and 25 kind-103 commands sit in `effects.toml`'s `commands` and
have no counterpart in `modifiers` — effect 10 carries twenty of them and only its kind-5 multiply
survived the import. The TOML keeps the raw command, so nothing is lost, but the schema has no
`tech_cost`/`tech_time` modifier and the effect interpreter cannot see them.

**U12 is still unanswered for HD.** genie's DE recordings carry `dt` per frame (genie-oracle runs
`frame.dt`; its fixtures use 20 ms), which is a property of DE's recording format, not of HD's
clock. openaok chose 16 ms by hand, commented `~60 Hz`, which is 62.5 Hz and 3.125 ticks per 50 ms
datum — its own second-based values land off the grid ours were chosen to land on (D16). Twenty
hertz stays a choice, and still the cheaper one. openaok's A* is likewise its own design, not
evidence about the original's pathers (U7).

**Divergence worth naming.** openaok targets macOS, Linux and Android, and not Windows. Its engine is
MIT while its build-time data tools link LGPL-3.0 `genieutils` — the boundary D12/D21 draw for us,
working in practice.

**Study list.** genie `docs/ENGINE_SYSTEMS.md` (nineteen systems, tick order, per-folder READMEs);
`crates/engine/genie-core/src/world/world_update.rs` — only the player whose turn it is runs its unit
AIs' full update, and the turn rotates each tick, so AI cadence in the original is per-player-turn,
not per-tick; openaok `src/verify/` — forty one-scenario-per-file checks, `Determinism.cpp` among
them, the shape our adversarial pass keeps reaching for.

**Licence.** genie is AGPL-3.0: read, nothing crosses. openaok is MIT and may be read freely; its
`third_party/genieutils` is LGPL-3.0 and must stay in tools. A field-role table is not
copyrightable, but the code that carries it is — "it was only a small function" is how that line
gets crossed.

## 2026-10-28 — two ports rebuilt around the tick, and a foundation rule we do not have

Four heads moved: `genie` 74331ec6→f30f36dc (38 commits), `openaok` 092ed1ad→d1b237ed (32), and
`SiegeEngineers/halfon` plus `aoe2techtree` to DE update 188329. The census this file relies on
was re-derived rather than trusted: `effects.toml` holds 97 kind-101 and 25 kind-103 commands,
kind 101's `b` is only 0–3 (37/17/1/42) and its `c` 0/1 (58/39), and the class totals are 0:106, 1:84,
2:117, 3:227, 4:1091, 5:576, 6:2, 11:2, 15:1, 102:942. The 2026-10-27 findings hold.

**genie: an object update no longer writes the world.** FD-045 has taken the core apart so that
`Unit::update` cannot touch another object: it writes into `ObjectOutputs` (40 channels, plus 15
unit-AI effects and 51 hand-offs) and `World::step_object` in `world/after_step.rs` applies them
after the update in a fixed order. The new `docs/EFFECTS.md` (137 lines, generated by
`scripts/effects.py`) lists every channel with the routine that emits it and where the caller
applies it: attribute adds, techs done, kills, releases and takes, a counted builder leaving,
remains and refunds, promotions, captured buildings, flare and sight events.

Two things in that tree are worth our attention, and neither is the code. First, `docs/ENGINE_SYSTEMS.md`
documents one tick: the command phase, then Gaia and players 1–8 in turn, each running gates open,
groups, the player's own update, every live object in list order, list removal, explored tiles
paying out, gates shut; after the loop the fog ghosts, the turn passing, the victory check and the
vision masks. List removal is the game's swap-remove, which skips the object that lands in the freed
slot until the next tick. Only the player whose turn it is runs its unit AIs fully.
Second, the file names in that system table are, per the doc, those that "the HD edition's debug
symbols name" (`act_atak.cpp`, `act_list.cpp`). If HD shipped symbols naming its routines, then
names for the update routine and for the pathers are available against the copy we already own —
which is exactly the anchor U12's breakpoint and U7's pather lack. Unconfirmed; one probe on our
own install would settle it.

Determinism, from the same doc and worth borrowing as a property rather than a design: the game
has eleven WELL512a streams, all re-seeded from the frame seed at the start of every tick, so no
draw reaches the next tick; equal elements sort by MSVC introsort because the order of equals
shows; objects update in list order. We have no RNG yet. When one arrives, seeding per tick from
the tick number is the cheap property (not eleven streams, not WELL512a).

U12 is still open, and genie now states why it always was: `tick(dt: u32)` takes the interval from
the recording's frame and no constant exists in the tree. Twenty hertz remains ours by D16.

**Divergence on the tick's side effects.** Deferred writes buy one thing: within a tick no object
observes another's half-finished update, so results depend on the order the game applies channels,
not on the order objects happen to run. We mutate directly (`crates/sim`), and our order is already
fixed by a deterministic list, so determinism is not at stake — this is fidelity. Adopting it would
cost a context plus an applier for behaviours we do not have yet (a kill ordering into refunds, a
promotion, a release). Record the order, borrow the checklist when units first affect each other,
restructure nothing now.

**openaok is now a console game.** A Nintendo Switch homebrew build with its own packager,
on-device network logging and file fetch, art decoded as it comes into view, plus an Android JDK-
21 build fix; releases are marked pre-release. Targets are now macOS, Linux, Android and Switch —
still no Windows. Not our plan, but it is the best evidence yet that an engine on that many
platforms needs the split their `src/hal/` makes: window, per-machine folders, touch and controller
played as a mouse, DRS archives and SLP decoding, texture atlases, audio device, sockets.

**Their asset path is the opposite of D18.** Sprites come straight from the SLPs in
`graphics.drs`, decoded on first sight and cached as atlases; there is no intermediate pack. That is
the cheapest way to run on install art and the least ready for original art. Our asset pack layer
keeps earning its cost.

**A mechanic we lack: a foundation holds no ground until first worked.** Their `docs/VERIFY.md`
`foundations` row: a placed foundation blocks nobody and is nobody's target, is seen only by its
side, and holds no footprint sight until a villager starts on it; delete refunds follow from that.
Our `Walk` grid is terrain only (`crates/sim/src/path.rs`, "terrain does not change during a match
yet"), so we neither block nor diverge yet — but when buildings start to block, the foundation must
not block until worked, or every villager's placing path changes under us.

**Spies/Treason, and a data identity that beats an id.** They find the tech by its effect, not its
number: `src/ecs/Techs.cpp:183` calls a tech Spies when its effect sets dat resource 183 above zero.
Our data agrees without being asked: effect 420 "Spies/Treason" is `[1, 183, 0, -1, 1.0]`, effect
673 "C-Bonus, Hide Enemies" is `[1, 183, 0, 0, 0.0]`, and tech 408 carries 420 at 200 gold,
research_time 1, requires 103, location 82. Their price scales that cost by the enemies' civilian
population (resource 37, clamped to 1–150) and a per-player rate (resource 85); our 5.7.2 dat holds
a flat 200 gold, so if HD scales, it scales in code. Recorded as a mechanic, not adopted: Spies is
far past where the sim is.

**A frame budget that does not touch determinism.** `src/main.cpp` gives the simulation 25 ms a
frame and, past it, drops the accumulator backlog and plays slower instead of spiralling; the
lockstep branch is untouched. They pair that with sight tables kept between ticks, an ally-sight
table, a bucket index for target search, and gates and herds skipped when out of reach. Ours is
tick-driven with no wall clock in the loop, which stays the simpler position.

**halfon and aoe2techtree: DE update 188329, nothing for us.** Both mirrored the balance patch —
elephant archer 873/875 to 70 food and 220/270 hp, a couple of attack values 3→2, a speed 1.5→1.45,
an armour class pair 1→2. Both track DE exclusively, so neither is evidence about 5.7.2; their value
is as a DE patch calendar, not as data (D5 keeps the dat authoritative).

**Registry moved.** `docs/mechanics/README.md` now marks U16 and U2 resolved, with the evidence
pointed back here. The code they unblock (`Meaning` carrying a tech reference; `tech_cost` and
`tech_time` modifiers for the 97 and 25 commands that have none) is still owed, test-first.

**Study list.** `genie` `docs/ENGINE_SYSTEMS.md` ("One tick", "One object's update", the determinism
section) and `docs/EFFECTS.md` as a map of what an update touches; `openaok` `src/ecs/Spies.cpp`
with `src/ecs/Techs.cpp:183` for effect-as-identity, and `docs/VERIFY.md`'s `foundations` row with
`src/ecs/Buildings` for the passability rule.

**Licence.** genie is AGPL-3.0 and its `EFFECTS.md` is generated from *its* ports: the channel list
is a fact about the game, the table, the script and the Rust types carrying it are not ours to
reuse. openaok stays MIT with LGPL-3.0 `genieutils` confined to build-time tools. "It was only a
small function" is how that line gets crossed; write the expression, not the file.

**Correction to the 2026-10-27 entry.** Its `effects.toml` line numbers (`:3770`, `:3656`, `:4028`)
were read before that file was regenerated on 2026-10-28 and no longer point at those commands. By
effect they are 626 "T-Bonus, Free Cartography" (`[11, 50, 1, -1, 1.0]` beside
`[1, 50, 1, -1, 1.0]`), 607 (`[15, 82, -1, 13, 1.25]`) and 669 (`[11, 3, 1, 13, 500.0]`). Cite
effect ids and command tuples, never lines in a generated file.

## 2026-10-29 — genie makes its tick a schedule and its divergence a field; openaok measures reach to the wall

**genie, 48 commits (`f30f36dc..19a3ed54`): the update became a declared schedule.** The steps now
live as `BEFORE_PLAYERS`, `EACH_PLAYER` and `AFTER_PLAYERS` arrays over `WorldStep`/`PlayerStep`
enums in `crates/engine/genie-core/src/world/schedule.rs` — 20 steps, each naming the DE routine it
ports (`FUN_141552990`, `world+0x18c`, slot 0x100) — and `scripts/schedule.py --check` renders them
into `docs/ENGINE_SYSTEMS.md`, so the doc cannot drift from the code. `World::tick_observed` runs the
same steps and shows the world after each one, which is what the new `harness steps` compares against
the game's state at the same point.

The `Context`/`ObjectOutputs` design from last week survives but is **shrinking**: the regenerated
`docs/EFFECTS.md` counts 15 world outputs, 15 unit AI effects and **46 hand-offs, down from 51**,
because stage B moved the hand-offs the game makes *inside* the update to the call site —
`world/lets.rs` lends the object or the world for a call that may meet it, so a kill reaches the
world at the hit, a flare at the volley, a promotion where the master changes, and a gate opens and
shuts within its own update. One such change (a builder's completion) was committed, reverted and
redone, which is the honest signal that the aliasing they were designing around is real.

**The comparison got a type.** `crates/base/genie-diff` derives `Diff`: two values of the same type
compared field by field, each difference carrying its path (`life.hp`, `actions[0].to[1]`,
`garrison.len`) and both sides' text. `#[diff(unsaved)]` marks a field the game's save does not hold;
`#[diff(gap = "why")]` marks a *known* difference, and the gaps are, in their words, "the work list
of what the comparison cannot check yet". Their oracle diffs every saved field of every object after
every step.

Also in this range: `genie-command-codec` reads and writes a recording's command packets as
genie-core's command structs, each command a struct with one `run` and one dispatch, its fields in
newtypes; `ActionKind` and `OrderKind` replace the unit AI's numeric action and order codes;
`scripts/lint_allows.py` fails on any `#[allow]` not registered in `.config/lint-allows.json`.

**openaok, 38 commits (`d1b237ed..c050533c`): it is now the better model of the original's geometry.**

- `58574aa` — **reach is measured between the dat's boxes.** `Combat::BoxOf` gives every entity a box
  (a building its footprint, anything else the box its dat size spans about its middle) and `Gap` is
  the straight distance between the two boxes, zero where they overlap. Every attack uses it now, not
  only the dead zone, and their comment carries a data fact worth having: "the dat's axes are a
  quarter turn from the grid's: its y extent is the grid's x".
- `b005beb` — **units pass over one another; nobody is pushed or slid.** A per-tick `Traffic` survey
  of bodies (`src/ecs/Navigation.h`) lets a route go *round* units standing still, motion ignores
  other units, and a unit stops when it comes up against a body standing on its goal. A crowd sent at
  a job takes side-by-side spots and waits for one to free (most of the 180 lines in
  `WorkerSystem`), checked by a new `src/verify/CrowdCheck.cpp`.
- `cc23f09` garrisoned archers and villagers each add an arrow, their damage a second over the
  building's own; `26a721c` an Ungarrison button; `f38a550` a garrison flag.
- `6c64468` a ship or a trebuchet turns to its target at the dat's turn rate before it shoots.
- `e357f88`, `1fed548`, `e40e1e3` — placement by the original's rules: uneven ground by the hill
  rules, a dock's middle on water with beach beside it, a gate's outline along its wall.
- `c86edbf` — the roadmap gains a seventh step, **The Conquerors**: the expansion's dat, archives,
  strings, scenarios, random map and AI scripts read from the player's own copy, the 1999 game
  unchanged. Same direction as us (install data first), arrived at independently.
- `c050533`, `320983a` — GitHub builds the Android APK and attaches it and the Switch zip to a
  release. Still no Windows target.

**Divergence — reach, and this one is worth acting on.** Ours compares **centre** distance to the
range and pads by both bodies' radii only for `min_range` (`crates/sim/src/lib.rs`, the `in_reach`
branch of `step`). So a skirmisher can hit a town centre from farther out than the original allows,
because the wall is nearer than the middle, and a building's "8 tiles" is eight tiles from its middle
rather than from its wall. The fix is bounded: units already carry `radius`
(`crates/data/src/units.rs:30`) and a square of `2r` is their box; the missing datum is a building's
footprint, which our schema does not have at all — a building is one tile in `Walk` (D54). **Cost:**
emit a footprint per building, measure attacks and approaches box-to-box, re-anchor the tests that
assume centre distance. Do it when buildings stop being one tile, not before.

**Divergence — the crowd at a work goal.** D52 says work goals are *not* exclusive, deliberately:
two villagers must be able to work one tree. openaok now does the opposite for work too — spots,
claimed and waited for. That is closer to what a player sees (villagers fan round a tree rather than
stacking) and it costs exactly the thing D53 declined to build: a claims table with a release on
every order end, plus a deadlock rule for when the last spot is taken. Recorded as a known
simplification; revisit if a probe ever shows villagers piling onto one tree.

**Divergence — routing round units.** Their routes bend around still bodies from a survey taken at
the top of the tick; ours go through anything that is not terrain or a wall (D54). We already keep
the bitset of unit tiles D52 paid for, so the layer is nearly free; the cost is route invalidation
when a body moves mid-route. The gain is crowd scenes only, so: noted, not scheduled.

**Better than ours, and cheap — the verify gate.** `docs/VERIFY.md` documents `--verify 3000`: one
headless run, named scenarios each printing one line, checked line by line, about thirty seconds.
One of those lines is `fixed point`: **no `float`, `double` or `ToFloat()` in the simulation's
sources.** Ours has `f64` in `apply_scalar` and the hp setup; if those are load-time only, a grep
gate over `crates/sim/src` costs one line of CI and catches the first slip into the tick. Worth
checking before asserting it.

**Same answer, better shape — divergence as data.** genie's `#[diff(gap = "why")]` makes every known
divergence an annotated field, so the list cannot rot the way a paragraph can. Adopting the *shape*
for our oracle comparisons (a table of field → why we differ, asserted by a test) costs a small
registry and no AGPL code.

**U12 has a third corroboration, for the wrong build.**
`crates/tools/genie-oracle/src/step_runs/tests.rs:18` writes
`genie_rec::de::Op::Sync { dt: 50 }`: a recording's sync carries its interval in milliseconds and
genie writes 50, as do its core tests ("the forager's whole updates (50 ms each)",
`world/tests.rs:12562`). genie reproduces DE build 158041 bit for bit, so 20 Hz is the step of the
one implementation that would fail if it were wrong — for DE's data, not for our 5.7.2. U12's status
is unchanged in kind and stronger in weight: two measurements, plus the bit-exact port's step.

**U7's shape is now documented, and it is not one pather.** `docs/ENGINE_SYSTEMS.md`'s systems table
names the game's pathing as *the tile pathfinder, the long pather, the short pather, the old hull
pather, the obstruction mesh and the zones* (`path.cpp`, `pathsys.cpp`, `mpathsys.cpp`,
`zone_map.cpp`). openaok independently ships one integer-cost A* per passability layer, flood-filled
regions, an `Approachable` test and an `ApproachPlanner` that spreads standing spots along a
building's sides — and is playable. Read together: exact arrival times would need the original's
stable of pathers, and a single A* with regions and an approach rule is the bounded-scope answer,
now with a peer that took it. Neither says *which* algorithm the original uses, so U7 stays open.

**Worth recording, not new: the unit AI runs for one player per tick.** "Only one player's unit AIs
run their full update in a tick: the player whose turn it is; the other players' only take their
orders and notifications" — pre-existing in `ENGINE_SYSTEMS.md`, read here beside the schedule. It
is the answer to why a per-unit stagger (`combat.aggro_scan_ticks`) is the wrong *shape*: the
original round-robins players, not units. Written into `determinism.md` as a divergence; changing
ours would shift every existing test's timing for something no player can see.

**Study list.** genie: `docs/ENGINE_SYSTEMS.md` (the generated schedule table, then "One object's
update"), `crates/base/genie-diff/README.md` with `src/lib.rs` (`Scope`, `SavedWithGaps`),
`world/schedule.rs` and `world/lets.rs`, `docs/DEBUGGING.md` for `harness steps`. openaok:
`src/pathing/Pathfinder.h` (regions, approachability, `Standing`), `src/ecs/Navigation.h`
(`Traffic`), `src/ecs/systems/MovementSystem.cpp:108` (the pass-over rule in three lines of
comment), `src/ecs/Combat.cpp` `BoxOf`/`Gap`, and `docs/VERIFY.md` as a model for a one-command gate.

**Never copy.** genie is **AGPL-3.0**. The schedule table, the diff derive, the command codec and
`EFFECTS.md` are its expression, generated from its ports; the facts they encode — the update's 20
steps and their order, the 50 ms sync, the effect channels — are facts about the game, to be written
in our own words and our own types. `BoxOf`/`Gap` is nine lines and MIT, and copying it would still
be copying, and would drag a footprint box into our sim before we have decided buildings are more
than one tile. openaok stays MIT with LGPL-3.0 `genieutils` confined to build-time tools. "It was
only a small function" is exactly the sentence this rule exists against.

## How the open-source projects handle "a worker keeps working" (2026-10-29)

*Read for item 9, after the acceptance match stalled with every villager idle. Censused from source, not from memory:
0 A.D. `master`, OpenRA `bleed`, openage `master`.*

**None of them publishes the test item 9 wants.** 0 A.D. tests components (57 files under
`simulation/components/tests/test_*.js`), openage tests units and demos (`openage/testing/testlist.py`), OpenRA tests
traits in NUnit. No project has "play this build order and tabulate the age timings" - balance is a human activity
there, measured with a bot, not with a test. So our scripted-timing approach is unusual, and it is unusual because
the owner asked for exactly that; nothing to copy, and nothing to be embarrassed about either.

**What they do solve is the behaviour, and 0 A.D.'s shape is the one worth taking.** `UnitAI.js` has an explicit
`FINDINGNEWTARGET` state, entered when the supply runs out, and it tries four things in order:

1. **Bank what is in hand first.** If the unit is carrying that resource and the *next* queued order is not a gather
   of the same resource, a `ReturnResource` order is spliced in front of it. A load is never silently abandoned.
2. **Find a neighbour, of the same *specific* type.** `FindNearbyResource` takes a filter, and the state's own filter
   refuses the previous target and keeps the type: *"Don't switch to a different type of huntable animal"* - and for
   meat, the same template. A hunter whose deer dies keeps hunting deer, not boars. The search itself filters on
   can-gather, **visible**, *available to this player*, in a 64-tile radius, with a TODO nobody has taken:
   *"extend this to exclude resources that already have lots of gatherers"*.
3. **Walk back to where the order started and look again**, on the theory that the next resource may be in fog.
4. **Give up at the dropsite, not in the field.** If there is still nothing, it walks to the nearest dropsite
   *"because that's a nice enough place to congregate and idle"* and finishes the order.

**OpenRA answers the same question with an activity that is re-entered every trip**: `Harvester` queues
`FindAndDeliverResources`, so a harvester never holds a target it has finished with.

**openage answers it with data.** `libopenage/gamestate/activity/` is a node graph - start/end nodes, task nodes,
`xor` gates, and events like `wait` - and `doc/code/game_simulation/activity.md` states the motivation in almost the
words of this problem: *"commands do not always translate to a single well-defined action ... branching paths, wait
states for events, triggers and feedback loops"*. "The resource ran out" is an edge in a definition, not a branch in
code.

**And the policy half is a bot, not a script.** 0 A.D.'s Petra keeps `targetNumWorkers` and `supportRatio`, derives
`wantedGatherRates` from its current plans, and each turn calls `pickMostNeededResources` - *"pick the resource which
most needs another worker"*, by the ratio of wanted to current rate. It also carries `lastFailedGather` per resource,
so a resource it could not serve is retried *differently* rather than in a loop. That is the "keep four on wood" a
timestamp script cannot say, and it is a policy over the same `Gather` orders the player uses.

**What we take:** the four-step chain (in that order), the specific-type filter, and a `lastFailedGather` analogue so a
worker that cannot reach anything stands down *visibly* instead of retrying for ever. **What we can do better than
them:** the crowding rule they left as a TODO - a node with N gatherers already on it should not attract an N+1st
while an idle one stands elsewhere. **What we deliberately do not take:** a full activity-graph engine (openage's
answer, and a rewrite of the tick for a benefit our one worker type cannot use yet).

## 2026-10-30 — genie deletes its deferred writes, and the original's tick turns out to be ordered

**genie, 107 commits (`19a3ed54..e7cc7766`): the effect channels are nearly gone, and the change is a
deletion.** `docs/EFFECTS.md`, regenerated by `scripts/effects.py`, now counts **0 world outputs, 14 unit
AI effects and 4 hand-offs** - 15 world outputs, 15 unit AI effects and 46 hand-offs yesterday, down from
51 the day before. `world/context.rs` is gone.

The `Context` had held **21 copies** of world and player values taken when an object's step began (the
world's time, construction rate, the turn's player, every player's attribute 97 and 204, the sight-takeover
flags, the dt in seconds); each now reads through the world (`c.w.world_time`, `c.w.players[p].computer`,
`seconds(c.dt)`), because that is what the game's objects do, and `PlayerFrame` went with them. The
replacement rule is narrower than "no direct writes": a call on **another** object is the world's routine,
at once; only what the update does to **itself** waits. The reason is mechanical - the acting object is out
of its slot for the length of its update, its stand-in findable by no id, so a self-call goes to the `Step`
(`world/step.rs`: the world, the id, dt, tick, the turn, and four small lists) and `World::step_object`
(`world/after_step.rs`) applies it after.

**That leaves the original's tick a sequence of objects, and ours is not one.** A call on another object
taking effect at once, combined with live reads of the world's and the players' fields, means a later
object in a tick sees what an earlier one did *this* tick - including a kill, since a dead object's actions
are torn down in its own life step before its head action would run. Our `Sim::step` (`crates/sim/src/lib.rs`)
does the opposite: one immutably-borrowed pass decides every entity's work against the state the tick
opened with, collecting `deltas`, `strikes`, `shots`, `landings`, `deposits`, and a second pass applies
them, so two units can land killing blows on each other in the same tick and both die, and a unit's order
of business is never affected by what a neighbour did to it earlier in the same tick.

**Three smaller changes of shape.** T3 gives each walking action its own `MoveTo` component holding its own
point (`+0x38`), and `walks_to` can no longer fail - two `unsupported` sites go (829 -> 828), with the
shared `Mover` keeping the point only for the four actions not yet migrated. T14 defines each repeated
literal once (the master type bytes, classes, ids, action states, player attribute indices), replacing
literals rather than aliasing them. T12 makes `World: Send + Sync` with `Spatial` losing its interior
mutability, so worlds can be run in parallel - many worlds, never threads inside one update.

**Panic-freedom became a campaign (FD-043 T11).** An index the input supplies - from a recording, a save,
the `.dat` - stopped being `v[i]`: `orders/` went from 234 index expressions to 1, `world/` 57 to 8,
`unit_ai/` 48 to 8, and every reader crate (`genie-dat`, `genie-save`, `genie-scx`, `genie-rec`, `genie-drs`,
`genie-cpx`) returns an error where it used to `expect` or `unreachable`, with the panic lints switched on.
They state the rule as a style rule: `v[i]` is a hidden `unwrap`, an id survives a list change and a
position does not.

**New in the repo, and the part worth an hour: `CODING_STYLE.md` §12, "Determinism".** The numeric type is
kept field by field; each sum and product is rounded on its own (no fused multiply-add, no `a * b / c`
rewritten as `a * (b / c)`); `wrapping_add` and its kin where the game's integers wrap, because a debug
panics and a release wraps and the two runs then differ; `/` and `%` (truncating, as the game's C++) rather
than `div_euclid`; float to integer through `cvttss2si` (`math::conversions`), not Rust's saturating `as`;
the game's own float functions (`math/fmath/`); its RNG stream in its order; **the game's list order - a
removal swaps the last element into the free place, never an order-preserving removal**; **sorts are MSVC's
unstable introsort** (`math/msvc.rs`), ties as the game's; and **no `HashMap` iteration**, enforced by
clippy's `iter_over_hash_type`. §16 lists the gates (format, clippy, file length, allowance lint, folder
READMEs, effects inventory, schedule, CRAP, tests on Linux/Windows/macOS, `wasm32-unknown-unknown`, doc
build); §15 says a new `#[allow]` fails `scripts/lint_allows.py --check` unless it carries a reason.
`cargo-mutants` moved off every push to a weekly whole-workspace run, 42,000 mutants in 256 shards.

**What this means for us, in three parts.**

- **D67's judgement holds, from the other side.** We wrote that genie's deferred-write schedule was "an
  order to keep, not an architecture to adopt". A year of work later the project that had the architecture
  deleted it, kept the order (the schedule is still 20 steps: 10 `WorldStep`, 10 `PlayerStep`), and replaced
  the channels with "call at once, and take the acting object out of the world while it runs". The idea
  worth keeping is that second half - absence resolves the aliasing a deferred write was working around -
  and we never needed it: our second pass is what a channel is for, and it is one pass, not 46.
- **The ordered tick is a real divergence and it is not our only one.** Our simultaneous-tick rule is
  defensible (it is order-independent by construction, which is a determinism advantage) but it is not the
  game's, and its visible effect is fights: two equal knights can trade blows to the death here and cannot
  there, and which of the two dies first there depends on player and slot order rather than on anything a
  player sees. Recorded in `docs/mechanics/determinism.md` and as **U18**; the cheap next step is one test
  ("a unit killed by an earlier blow still swings") to pin what we actually do, not a refactor of the tick.
- **One lint, verified available, that we do not have.** `clippy::iter_over_hash_type` exists in our
  toolchain (rustc 1.99.1) and fires on a `HashMap` walk, and this workspace has no `[workspace.lints]`
  section at all, so determinism rule 3 ("never by hash-map order") currently rests on review alone. Cost:
  one key, no code change (`crates/` holds no `HashMap` in the sim today).

**Study list.** `crates/engine/genie-core/src/world/step.rs` (the eleven fields, and the doc comment that states
the at-once/after rule in three sentences), `world/after_step.rs`, `objects/unit/update.rs` (the order:
motion, life step, animation, "actions past life", then the action list), `docs/EFFECTS.md`'s header
paragraph, and `CODING_STYLE.md` §12 with §15-16 (lints and gates). For the shift in vocabulary: commit
`94f902f` (the 21 snapshots), `ebaf8ab` (Context -> Step), `7402ee9` (the MoveTo's point), `073b2b1` and
`2b9da9c` (a group command runs as a group command, which we have no groups for).

**Never copy.** genie is **AGPL-3.0**. `CODING_STYLE.md`, the schedule arrays, `EFFECTS.md` and the effect
inventory script are its expression; the determinism section is prose written against its own ports, and it
would be the easiest thing in the repository to lift by accident because it reads like a checklist. What is
transferable is the *facts about the game* it names - lists swap-remove, sorts are MSVC introsort and
unstable, the sim is float and depends on exact FP semantics, the update order is Gaia then players then
objects - and those go into our docs in our words, as ours already do. "It was only a small function" is
the sentence this rule exists against, and a style guide is larger than a small function.

## Do trees have hit points, and is there a felling phase? (2026-10-30)

Read from the dat (`empires2_x2_p1.dat`, civilisation 0), because the owner remembers trees with hit points that fall when
they are cut down:

| unit id | what | `hit_points` |
|---|---|---|
| 349, 350, 351, 413, 414 | forest trees | **20** |
| 411 | a tree variant | **30** |
| 354 | a small tree/plant | **25** |
| 59 (forage bush), 66 (gold), 102 (stone) | resource nodes that are not trees | **0** |

So the owner's memory is right about the **data**: trees carry hit points and the number varies (20/25/30), while every
other resource node carries none. What the data cannot say is whether those hit points drive a **felling phase** before
gathering: nothing in the dat expresses "cut down, then harvest the fallen trunk", and in Age of Empires II the wood
arrives as the villager chops, with the tree disappearing when its wood reaches zero.

Our engine currently matches the second reading (wood per chop) *except* for the half that the parked tests in
`crates/sim/tests/depletion.rs` describe: an emptied tree keeps its entity and its blocked tile, when the game removes the
object and frees the ground.

## Farms and the villager upgrades: what the data says (2026-10-30)

Read from our own generated tables (`config/gamedata/effects.toml`, `techs.toml`) and the dat.

**Farm capacity is a resource modifier on resource 36** (the pack's `[farm] food_resource`), and there are exactly four
in the game:

| effect | name | resource 36 |
|---|---|---|
| 14 | **Horse Collar** | **+75** |
| 13 | **Heavy Plow** | **+125** |
| 12 | **Crop Rotation** | **+175** |
| 402 | Chinese Team Bonus | +45 |

The engine already reads resource 36 for `farm_food_total(player)`, so the farm-upgrade line needs no new data - only the
rule for *when* an upgraded total applies (a new farm, or the one already standing).

**A farm is worked by standing on it and gathering at a rate** - `[farm] rate = 0.4` per second, `use_villager_rate =
false` in content, with the mechanism's unresolved note already recorded there. Farms are walkable, pinned by
`crates/sim/tests/walkable.rs`.

**Not yet verifiable from our tables:** the speed and gather-rate techs (Wheelbarrow, Hand Cart, Double-Bit Axe, Bow Saw,
Two-Man Saw). `effects.toml` names only a handful of modifier attributes - `attack`, `gather_rate`, `carry`, armour - and
**`speed` does not appear at all**, so either the dat encodes those upgrades under attribute ids our generator has no name
for, or the effects carry them as unit *commands* rather than modifiers. This is the same extractor gap that made every
unit's `attacks` list empty; it needs the attribute-name table completed before any of those numbers can be quoted.

## 2026-10-31 — genie makes every id a type; openaok puts the computer players in and lays the blows apart

**genie, 87 commits (`e7cc7766..10af9143`), and the theme has one name: T9.** Nearly every commit in the range
turns one meaning that had been an integer into its own type: `ObjectId`, `MasterId`, `TechId`, `PlayerId`,
`GroupId`, `AttributeId`, `MasterKind`, `MasterAttribute`, `ActionType`, `ClassId`, `OrderTargetType`,
`AttackCategory`, `GatherGroup`, `NotifyKind`, `ObstructionType`, `ObstructionClass`, `FormationKind`,
`EventKind`, `PlayerType`, `Relation`/`UnitRelation`; and on the map `Point`, `GroundOffset`, `Rect`,
`Segment`, `GridSize`, `Tile`, `TileOffset`, `TileRect`, `Radii`, `Footprint`, `Axis`. `ObjectId::raw` and
`impl ObjectKey for i32` are deleted - the raw value survives only at outgoing boundaries (the codec's encoder,
notify parameters, report lines, sort keys, sums of the game's integers). `CODING_STYLE.md` §5 states the rules:
one sweep per type, the raw value only at the boundary, an enum for each of the game's unions of an integer and
a flag (`Issuer`, `NearestAttacker`, `UnloadPick`, `GroupTarget`), and "parse, don't validate".

**And the sweep found a bug no one had asked for.** `Entry`'s derived `Default` gave a production-queue slot
`master: None`, which the game writes as −1; but a slot that the buffer's growth adds is *zeroed*, and the save
holds `master 0` there. `oracle_farm`'s comparison of an Empire Wars start against the game's own farms failed
on the empty slots. The fix is a written-out `Entry::default` (master 0, technology 0, no costs, button 0), and
the lesson generalises past genie: **`None` and zeroed memory are different values, and comparing against the
original's own output is the only thing that tells you which one it meant.** We hold several `Option`s whose
`None` stands for the game's −1 (`target`, `drop_site`, `inside`); nothing in `crates/sim` pins what a *saved*
world has in a slot the game would have zeroed.

**The combat read got a name.** `combat/victim_reads.rs` (new, 175 lines) is "what a hit reads of its victim":
`victim_of` (the master's values and the unit's own, the player's elevation attributes, the terrain defence of
its tile, the game's `mode_680`) and `victim_in` (both directions of alliance, whether the victim's place is a
guess, its place in its tile's list, a building's annexes). `victims.rs` gave up 246 lines to it. It is a
read-model, not a snapshot: it reads at the moment the hit lands.

**Nothing under `world/` moved.** `world/step.rs`, `after_step.rs` and `objects/unit/update.rs` carry no change
in this range, so yesterday's finding stands as written (U18: the original's tick is a sequence of objects, ours
is simultaneous).

**openaok, 104 commits (`c050533c..49d4c9b7`): the computer players, then a performance pass.** About forty
commits are AI, and not toy AI: walls on perimeters with other buildings kept off the line, attack groups made,
filled, gathered on a leader and sent once the enemy is known, the game's target evaluation (each known enemy
thing scored out of 100 for how soon the group would destroy it and how near it is, economic buildings after the
rest, walls last), Monks fetching relics, fishing ships and warship groups, allied computer players sharing what
they find and answering calls for help, difficulty scaling (the Hardest is given 500 of each resource with every
age), spies and Treason. `src/ai/` gains `Knowledge`, `Relics`, `Walls`, `Costs`. Then about thirty commits of
*measured* optimisation behind a `--perf` flag and a stress scenario (eight computer players, giant map, Imperial
Age, armies and fleets, ~3,000 units and buildings): **about a third of a millisecond a tick, ~100 ns an
entity**. Our own probe is 15-19 ns/entity at 2,126 entities with no AI, no route load and no rendering, so their
figure is a full-game budget to hold ours against later, not a target now.

The techniques worth opening: one packed sort key per unit in the tick's spatial survey, then **re-sorting last
tick's order instead of sorting afresh** (nearly-sorted, so insertion); a landmark-based A* estimate (terrain
landmarks costed with the map, re-costed only when terrain changes what a layer may cross) so the search no
longer floods the land behind water and cliffs; a search budget tied to the route's length ("a chase into a
crowd walks as far as the search got and plans again"); and a square root that starts from the hardware's and is
corrected to the exact integer floor, "the same result on every machine, many times faster".

**Two combat-timing facts, both new.** "A blow begun lands on its target" - the swing remembers its victim, so a
scout between two wolves wounds the one it swings at. And **volleys are spread on purpose**: soldiers set on the
same enemy begin their first blow up to six tenths of a second apart, so a line of archers does not loose every
arrow on one instant. That second one is a recorded deviation from the original (`docs/IMPROVEMENTS.md`), and it
is the other answer to the problem our simultaneous tick leaves open: they kept an ordered 60 Hz tick and broke
the simultaneity by hand; we broke the order and left the simultaneity.

**Their tick is 60 Hz and has always been fixed point.** `docs/ARCHITECTURE.md`: 32.32 fixed point on a fixed
16 ms tick (the README says 60 Hz), where genie's DE port is 50 ms. Two projects that both claim the original's
feel, at 20 Hz and at 60, is the strongest evidence yet that **the tick rate is a quantisation choice rather
than a fidelity requirement** - which is also what our scenario format already assumes (D16: seconds, never
ticks).

**Platform: they now ship Windows**, which leaves no host we name and not this one. MinGW-w64 build, SDL
included as `<SDL2/...>`, Winsock linked, runtimes linked in, `windows/build.sh` laying out the zip,
`OpenAoK.bat` preparing the data and starting the game, CI publishing on a tag; the data tools gained UTF-8 and
plain newlines so Windows prepares the same files. Their data preparation is a **build-time** step - unpack the
CD's cabinet, dump the dat, play from a folder - where ours is D81's runtime chain resolved by id. Simpler for
them; no mod can override an id for them.

**Verification is a product in itself.** `--verify` builds its own world from a fixed seed in about forty
scenarios and compares each printed line: a golden world hash over 3,000 ticks, "no `float`, `double` or
`ToFloat()`" in `src/ecs`, `src/pathfinding`, `src/physics`, `src/ai`, a lockstep host and client over loopback
*with a desync caught on purpose*, and one scenario per mechanic - `foundations` alone covers refunds, footprint
sight, overlapping sites, hill rules and a half-ashore dock. Our `crates/sim/tests/no_float.rs` came from this
gate; the inventory is a checklist to measure our own coverage against, not a file to port.

**yanfengliu/aoe2, first look (`61758598`), and it is not what the watchlist assumed.** A TypeScript browser
AoE2-style prototype on a *sibling* engine, `yanfengliu/civ-engine` (MIT, "an AI-native, AI-first game engine
built for civilization scale simulation games"), rendered by another sibling package (`voxel`) in Three.js, with
all art procedural and original, bit-exact replays, and an LLM-agent playtest campaign loop whose bundles replay
in the app. Its own commits this month are "canon sync" against a fleet governance repository, not engine work,
so the repository worth reading is `civ-engine` - and it is TypeScript. Keep it on the list for one reason: it
is the only project here that took D18's B-case first, and its answer to the cost of original assets is a
renderer, not an engine.

**aoc-reference-data:** one commit, five lines in `data/players.yaml`. Nothing.

**Study list.** `crates/engine/genie-core/src/combat/victim_reads.rs` (the two functions and their doc comments,
175 lines); commit `4feb5099` (a default that was −1 where the game's memory was 0, and the oracle that said
so); `CODING_STYLE.md` §5 in full (the boundary rule and the union-enums) after `62afd442`; openaok's
`docs/ARCHITECTURE.md` (especially "Passability per terrain restriction" - one passability layer per terrain
set, each with its connected regions, the asking player's key in the upper bits so a gate opens to its owner and
allies) and `docs/VERIFY.md`'s table; `src/core/Costs.h` with `src/verify/Stress.cpp` for the per-system budget.

**Never copy.** genie is **AGPL-3.0**. The newtype list is the tempting part and it is the dangerous part: the
*decision* (which meanings deserve types) is a design fact anyone would arrive at, but the names, the boundary
rule, the union-enums and the commit-by-commit order of the sweep are their expression, and §5 is a style guide,
not a small function. openaok is **MIT**, which makes it licence-compatible and therefore the *easier* mistake:
its dat reader is not. `THIRD_PARTY_NOTICES.md` names `genieutils` as **LGPL-3.0** (used only by the data
tools, with GPL-3.0 beside it), and the Indeo 5 decoder as LGPL-2.1 - so "openaok is MIT, I can lift its `.dat`
parsing" is wrong twice over. `yanfengliu/*` is MIT throughout and the cleanest of the four, which still does
not make its TypeScript a design we can copy into a Rust sim.

## 2026-11-01 — genie ends the newtype sweep with one real fix; openaok decides where a unit stands

**genie, 130 commits (`10af9143..2f0ac827`; 612 files, +51,688 / -24,762), and 129 of them begin `T9:`.** The
sweep continues to the end of the type list rather than changing course: the clock and every timer
(`WorldTime`, `Millis`, `Seconds`), the map's `Tile`/`TileRect`/`GridSize`/`Distance`/`FixedPoint`, the pathers'
`NodeIndex`/`Cell`/`CellEdges`/`RayFraction`/`WalkResult`, the states (`ObjectState` and one enum per action:
`AttackState`, `GatherState`, `BuildState`, ...), `EffectCommand` by kind, `TechType`, `CivId`, `ClassMask`,
`ClassAmount` of a `DamageClass`, `AttackPriority`, `UnitStance`, and on the player's side `PlayerSet` and
`VisionBits` as `bitflags`. `CODING_STYLE.md` gained the bitflags rule that this half of the sweep needed: a set
of bits is a `bitflags` type, the bits that have a meaning are named, `const _ = !0;` so no operation can drop one,
and a word read from the save is built with `from_bits_retain`, never `from_bits_truncate`. The codec and the
oracle moved with it (39 files of `genie-oracle`, the command codec's encoder), which is what "the raw value only
at the boundary" costs when the boundary is a save format.

**One commit is not a rename, and it is the one to read: `d9280ea5`.** `Player::resources` (attributes 0-3) and
`Player::construction_rate` (attribute 195) were two copies of one thing, filled from the save's attribute array at
import. Every add and store wrote 0-3 into `resources`, so `attributes[0..4]` went stale; nothing wrote
`construction_rate` at all after the import, so **a change of attribute 195 never reached a builder's work or the
planner**. `Player::attributes` is now the one column (player+0x100, count at +0x90), `resources()` and
`construction_rate()` derive their four values and 195 where they are read, and the store, escrow, tribute,
treason, BUILD cost, repair payment and the forced replay all read it. A cost in an attribute past the four now
pays from that attribute, which closes their "a cost in a resource other than the four" gap. The lesson is the same
shape as last week's `Entry` default, seen from the other side: last week a *derived* default was wrong for a
zeroed slot; this week a *copied* field was stale because two places held one meaning.

**Two more defects the sweep surfaced, both derived defaults.** `5d11a8ea`: the dying building's annex test read
sprite 0 - the old i16 field's derived default - where `SpriteId`'s `None` now stands; it reads the master's
destruction sprite, which is the game's path, and the note carries a dat fact for the asset pack: **111 of the
447 buildings have no destruction sprite.** `ab8d99fa`: `GameVector` and `BVector` were one meaning written twice
in the game's (x, height, y) order, and are now one type.

**What that costs us, measured.** `crates/sim` holds no player attribute column at all: stockpiles are fixed rows
of `MAX_RESOURCES` and there is no 195. Two measurements against our own dat, because genie's column is DE's:

- **No effect in 5.7.2 touches attribute 195.** Of 798 effects and 3,306 commands, the decoded modifiers name 25
  distinct attributes and 195 is not among them; no raw command of kind 0/4/5 carries `a = 195` either. So 5.7's
  builders-work-faster bonus (the Spanish one, if 5.7 has it) **cannot come from the dat**, and our content pack
  has to carry it as an override - the same shape as the other hardcoded civ bonuses. Verify by oracle before
  writing it: build the same barracks with a Spanish and a British villager on the same ground, and time it.
- **The per-civ `resources` array is 211 long in all 32 rows, holds 30 non-zero values, and the 31 playable civs
  differ from each other in exactly one slot: index 34, where the Aztecs have `2.0` and everyone else `0.0`.**
  (Gaia differs from all of them at 36, 62, 63, 78 - `175`, `20`, `32000`, `0.3` - which are the playable civs'
  values.) Index 195 is `0.0` in every row, Gaia included. That is U8 shrunk from "190 entries to map" to "one
  index with a civ-level difference and four entries that are the same for everyone", and it agrees with U13:
  civ identity is in `tech_tree_effect_id`, not in this array.

**openaok, 13 commits (`49d4c9b7..6c9e64c5`; 25 files, +395 / -46): the last of the computer players, and where a
unit stands.** Two clusters matter to us, and the first lands on this week's work (D85's garrisoned recruit, D76's
footprints).

**`src/pathfinding/ApproachPlanner.h/.cpp` - `FindStandingSpot`.** Each caller asks for itself, from where it is:
the planner walks the target's perimeter at a `standoff` (the worker's reach plus its own half-width), starts at
the point of the caller's own face nearest to it, and steps outward +1, -1, +2, -2 so the answer is always the
nearest usable spot. Two passes: the caller's own face at quarter-worker grain, then the whole perimeter by whole
worker-widths - "a crowd fills the wall in front of it before anyone is sent round a corner". Three rules here
are worth more than the code:

- **A walker counts by its destination, never its position**, so the taken list does not change under a replan and
  a villager on its way to a wall does not keep losing the spot it was given.
- **Each taken spot is tested against that body's own room**, not one fixed clearance: `8e2cef5` changed
  `gap < clearance` to `gap < taken_room[i]` so a large body and a small one can each stand as close as they
  actually allow.
- **The spot is a function of the asker and the taken list, not a reservation in the world.** There is no
  placement pass to keep in sync; the same inputs give the same spot on every machine, which is why it survives
  their determinism gate.

`4b7ab96` extends the same planner to soldiers set on a building, spread along its walls; `d3d9857` adds
`KeepLane`, the march: a group of three or more on one far target has each unit's waypoints shifted sideways by
its lateral offset from the group's centroid, **tapered to zero within 6 tiles of the target**, and each shifted
point is kept only if it is passable and clear of bodies for that unit's own radius - so a group goes round a
corner abreast instead of in file, and closes up as it arrives.

**The search budget became a tick budget.** `AStar::Searched()` returns a running count of expansions (incremented
in both `FindPath` and `FindRoute`), and `src/ecs/Combat.cpp` stops a tick's chase replanning at either 8 plans or
**6,000 tiles expanded past the first plan** - so an army ordered at one far target replans over a few ticks
instead of stalling the one. Last week the budget was per search (a route's own length); this is the same idea
applied to the tick's total, and it is deterministic because expansions are. It is the cheapest answer we have
seen to "pathing is fine per unit and ruinous for an army", and it costs one counter.

**Their determinism gate moved with the behaviour, visibly.** The golden hash in `tools/check_determinism.sh` went
`7627c023a5957619` -> `221acd07913e73ac`, i.e. a behaviour change is a deliberate edit to the gate rather than a
tolerated drift, and a new `walkers` scenario runs four computer players for ten minutes on Arabia *and* Islands
and fails if a villager stands still on its way to work for ten seconds. Population limits reach 1,000 and the
computer players play above 200 by scaling their plan for 200, which is a content-side answer to a limit we have
in the engine as a constant.

**Divergence that matters.** Placement is the live one. They decide a spot by a deterministic scan of a target's
perimeter with a taken list, at the moment the order is given; we decide on the map (footprint masks, and garrison
when the tile is blocked). Theirs has no global placement pass at all and no cost when nothing moves; ours has to
answer "who else is coming" where they simply carry it in the request. Adopting it would mean a per-order spot
pick plus a per-target taken list, and it would replace D85's garrison fallback with a weaker one only when the
whole perimeter is full - which is the behaviour the game appears to have. Everything else stands as recorded: the
tick is still 16 ms fixed point, the engine still knows the dat's particulars (D17 unchanged on both sides), and
neither project has moved on assets (D18).

**Study list.** `src/pathfinding/ApproachPlanner.h` (the `ApproachRequest` comment block names every input and why)
with `FindStandingSpot` below it - about 120 lines in total, and the only thing this week that would change a
design of ours; `src/ecs/Combat.cpp` around `kChaseSearchPerPass` and `KeepLane`; genie's `d9280ea5` commit body
(one column, and the list of every reader that had to move); `5d11a8ea` for the destruction-sprite count;
`CODING_STYLE.md`'s bitflags rule after this range.

**Never copy.** genie is **AGPL-3.0** (and now carries `LICENSE-GPL-3.0` beside it) - the one-column fix is a
*model* fact we can re-derive, not a diff to port, and the sweep's value is the list of meanings, which is
theirs. openaok is **MIT**, and this is exactly the week the "it is only a small function" thought arrives: 120
lines of perimeter scan is the most liftable-looking code either project has produced. The rules above (destination
not position, a body's own room, the spot a function of asker and taken list) are what we would take; the file is
not, because its `standoff`/`clearance` numbers and its two-pass grain are the game's feel arrived at by their own
tuning, and copying them would give us their tuning without their evidence.

## 2026-11-02 — the guide that names the numbers, and U19 falls

**The smallest of the three moved the most.** `Divy1211/AoE2DE_UGC_Guide` (`bda6dec6`, first look) is not an engine: it is
a GPL-3.0 prose guide to the game's own tables, written for scenario designers and data modders, and it carries what the
question register has been asking since 2026-10-23 — **names for the numbers**.

- `docs/general/resources/resources.md` (4,483 lines) is the **player-resource table**: every id from 0 upward named,
  with its per-civ defaults. This is the array `civs.toml` holds — 4 population headroom, 6 current age, 23/24/25 the
  Castle/Imperial/Feudal age techs, 36 farm food amount (**default 175**, Chinese 220, "what horse collar etc.
  modify"), 84 starting villagers, 88 fish trap food, **195 construction rate modifier — 0 default, 1.3 Spanish**.
- `docs/general/attributes/attributes.md` (1,662 lines) is the **unit attribute table**, and its 195 is a *different*
  195: "Initiated Tech Id". Two namespaces, one number.
- `docs/general/damage_calculation.md` lists all **38 damage classes** by name and id (0 Wonder, 1 Infantry, 3 Base
  Pierce, 4 Base Melee, 11 All Buildings except Port, 13 Stone Defense, 22 Walls & Gates, 36 Heroes and Kings, 37
  Hussite Wagons) — U3's table. Its own foreword says it is outdated on the formula, and it claims a per-unit **Base
  Armour of 1000**, which is a claim to test rather than to adopt.
- Its RMS, scenario-binary and AI pages are empty stubs, so it says nothing about `world-rms.md`.

Believed only after a check against our own file: resource 23/24/25 = **102/103/101** (Castle/Imperial/Feudal age techs),
36 = **175**, 84 = **3**, 88 = **700** — every one exactly the value in `config/gamedata/civs.toml`. `Zaydme/openaok`'s
`Core::Rules::Res` constants name the same indices independently (36 farm food, 84 starting villagers, 88 fish trap, 23/24/25
the age techs), so the table is confirmed by three sources with no disagreement.

**U19 is answered, and the last report was wrong about it.** The Spanish bonus *is* in the dat, as a **resource**, not an
attribute: effect **446 "Spanish Technology Tree"** carries `[1, 195, 0, -1, 1.3]` — kind 1 (resource), resource 195,
`b = 0` (set), value 1.3. The guide says what that means — "builder work rate multiplier", and "the actual work rate for
builders is given by `construction_rate_mod * builder.default_work_rate`" — and lists 0 default, 1.3 Spanish. The
2026-11-01 census said "no effect in 5.7.2 touches attribute 195" and concluded the bonus "cannot come from the dat". The
census was true of kinds 0/4/5 and I did not look at kind 1, which is where the answer was; attribute 195 is Initiated
Tech Id and resource 195 is the construction rate. A search named after a number finds the wrong namespace twice.

**And the same command shape gives the farm its base, which we have 75 too high.** Resource 36 is 175 in every playable
civ's row, and the farm techs are kind-1 *adds* to it — Horse Collar `[1, 36, 1, -1, 75]`, Heavy Plow +125, Crop Rotation
+175, Chinese team bonus +45 — so 175 + 75 = **250**, the published figure, which is where our `food_per_farm = 250` came
from. `Sim::farm_food_total` then adds the techs *on top of* 250, so a Horse Collar farm here holds **325 where the game
holds 250**, and a Chinese one 295 where the game holds 220. U20.

**genie, 84 commits (`2f0ac827..0c133548`; 801 files, +47,054 / -23,509).** Four streams, and the one that carries a lesson
for us is again a defect rather than a rename.

- **`93293d63`: `Player::computer` was a copy of `Player::kind` (player+0x10) that the import never set.** genie-oracle
  wrote `false` for every player, so every test of the game's `player+0x10 == 3` answered "human" for a computer player.
  The field is gone, `PlayerType::is_computer` asks the type, and 160 of 14,110 recordings now stop at update 1 on
  computer branches they do not model — the branch set had been invisible. Third week, same shape: a copied field with no
  writer (week 1 a derived default, week 2 two copies of one column, this week a copy nothing filled).
- **T4, the objects' "parts".** The world gained one table by object id (`World::index`, as the game's own `world+0x168`
  does), and the per-object layers left the row for `World::parts` — actions, building, combat, the mover, the unit AI.
  An object taken out of its player's list for its own update is not findable in the index while it is out — the game's
  own behaviour, ported — which is one more piece of the sequential-order picture U18 is about. Every step claims "bit
  for bit" against a recording.
- **`3e13b4df`: a unit's top speed is read from the sprite it holds, not from its master.** A spawned deer ran at 1.4003
  because the mover kept the master's *running* sprite's speed; the game reads slot 65 off the sprite the object actually
  holds (0.737 for that deer). Our sim reads one speed per unit and never re-reads it, which is right for a walker and
  wrong for anything that changes sprite.
- **`bd106a43`: a building lets go its links to objects past state 6**, and the long pather now asks the gate on its own
  tile whether it lets this player through (unlocked, both alliances, a transform-capable master) instead of walking round
  it. Found by a diverging recording, then ported from the game's function.
- `a7628788` makes the sprite table a dense column by sprite id; T15 adds an RFC 430 casing gate; T9b finishes the newtype
  sweep into the player and the action states.

**openaok, 83 commits (`6c9e64c5..7e50543e`; 239 files, +27,399 / -1,697).** Three clusters.

- **Platforms: the iOS port merged, and the docs now name six targets** — Windows, macOS, Linux, Android, iPhone/iPad and
  the Switch, from one `src/` tree, SDL2 behind a HAL, the original's 800x600/1024x768/1280x1024 frame drawn to an
  off-screen texture and letterboxed into the window (nearest-neighbour at whole-number scales, filtered otherwise).
- **The engine documented itself: 43 markdown pages under `docs/`, a VitePress site.** `docs/engine/pathfinding.md` (508
  lines), `economy.md`, `combat.md`, `data.md`, `determinism.md`, `rendering/*`, `platforms.md`,
  `development/performance.md`. This is the first public cost model for "a cheap A* that feels like AoE2", and it is the
  study item of the week.
- **Farms are worked on the field, spot by spot.** A farmer stands *on* the plot, works one spot for one unit of food's
  time, then steps a tile or so to another spot and works again — gathering while it steps, stopping only for the trip to
  the drop site. The spot is a function of the farmer, the farm and the count of spots so far, so it needs no random
  stream. A farm's food is not its own storage but its owner's **resource 36** at the moment it is laid, which is how a
  farm tech reaches only farms laid after it. Also new: a load is taken only to a *finished* drop site, a spent farm
  leaves the dead farm unit that is rebuilt by right-clicking it, a fish trap leaves its own dead unit for Fishing Ships.

**Divergence.** Unchanged on D17 (both still put the dat's particulars inside the engine — genie by porting the game's
structs and offsets, openaok by a build-time `rules.json`; neither has moved toward our four layers) and on D18 (no
original art from either; their player-colour work is a renderer fact, below). What is new:

- **Platform is now a real difference and their answer is better than our absence of one.** Six targets including phones
  and a console, from one source tree, with the interface laid out in the original's pixel space and scaled at the end.
  That is exactly the shape D18's asset pack wants — sprite refs stay at original resolution and a different screen is a
  scale factor, not a second layout. Cost to us: a HAL boundary and a fixed frame, which are meaningful decisions and
  cannot be judged before a renderer exists. Record it, do not adopt it yet.
- **U7: still one integer A*, and the published cost model is complete.** `kStraight 10`, `kDiagonal 14`,
  `kBesideClosed 4`, `kPastStanding 40`; octile distance raised by 8 per-layer landmark distance fields (corners and
  edge middles, measured at load); short routes budgeted `256 + 64 x` their length, others 20,000 expansions; ties
  broken by one 64-bit key. New this week: **shared walks** (a route planned this tick for the same point, on the same
  ground, from within 2 tiles, is copied rather than searched), **marching** (a group is left out of the standing list it
  would plan around), and **a crowd over 32 tiles at the goal costs nothing to cross** — the route goes straight in and
  units stop against whoever they meet, which is the opposite of our "go inside / garrison" (D85/D76). Nothing in the
  recorded decision changes; the shared walk is the one piece we do not have and could use.
- **Determinism.** Their gate is our `no_float.rs` (a script that greps simulation code for float literals) plus a golden
  world hash; their tick states the rule "where an outcome depends on which entity goes first, collect them and sort by
  id". genie's T4 gives the mechanism behind U18's "sequence, not a snapshot" — an object is out of the world's id table
  while it updates — but no project yet says whether a unit killed earlier in a tick still swings.
- **Asset pipeline.** openaok bakes each player's colour into shared growing texture pages so a screen full of sprites
  draws in a few batches, and indexes graphics through a table built once. Both are "entity+state+owner → one sprite id in
  a dense table" facts, which is the asset pack's core; neither is a dat format decision that touches us.

**Study list.** The guide's `docs/general/resources/resources.md` entries for 34 ("Unused Resource 034 … known to sometimes
have some values" — exactly where the Aztecs' lone `2.0` sits), 36, 62, 63, 78, 195 and 196, and its
`docs/general/damage_calculation.md` class table for U3; openaok's `docs/engine/economy.md` ("Its food" and "On the
field", about 60 lines), `docs/engine/pathfinding.md` ("Who stands in the way", "Units sent together", "The budget" —
about 150 lines) and `docs/engine/platforms.md` for the frame model; genie's `3e13b4df`, `bd106a43` and `a7628788` commit
bodies.

**Never copy.** The UGC guide is **GPL-3.0**, and it is new to this list precisely because a docs repository feels
harmless: the ids and the names are facts, its prose and the arrangement of its tables are not. Take the id, write our own
sentence, cite the page. genie is AGPL-3.0; openaok is MIT but its dat reader is `genieutils`, LGPL-3.0. This week's "it is
only a small function" candidate is openaok's `Farmland()`, about twenty lines — and what we want from it is the *rule*
(the storage entry names which resource line a farm draws on; the owner's table gives the amount), not the function.

**Open questions.**

- **U19 closed** — with the correction above. What is left is ours, not the data's: `build` progress counts builder-ticks
  and never reads resource 195, and a civ's `tech_tree_effect` is read only for its kind-2 bars, so the 1.3 is loaded and
  unused. Two slices, test-first: the tech-tree effect's kind-1 sets applied at match start, and `build` progress
  multiplied by resource 195 (0 meaning 1.0). Test: a Spanish barracks reaches 100% in 1.3x fewer working ticks than a
  British one, on the same ground.
- **U20 new** — the farm food base is 175 (dat, resource 36), not 250; the three techs add to it and the Chinese team bonus
  adds 45. `farm_food_total` adds the techs on top of the published 250, so Horse Collar gives 325 where the game gives
  250. The guide names the resource, openaok reads it the same way, and our own file agrees on the base; the fix is to
  read the base from content per civ rather than from a constant.
- **U8 answered** — the 211-entry array is the player-resource table, named entry by entry, and the 31 playable civs agree
  on every value except index 34, which the community table itself calls "unused but known to sometimes have some values".
  Civ identity is not here, again (U13). The one action left is to decide whether the content pack carries the names.
- **U3 answered** by the class table (0–37); the "Base Armour of 1000" claim needs an oracle test before it enters
  `combat.md`.
- **U18 unchanged, third week**, now with the id-table detail. **U7 updated**: shared walks, and a crowd at the goal is
  crossed rather than gone round.

## 2026-11-03 — genie turns the exe's constants into data, and its attribute list names a defect of ours

**Forty-seven commits between the two, and the useful thing came out of a generated name table rather than a design essay.**

`librematch/genie` (`0c133548→add94a62`, 37 commits, 964 files, +62,385/−36,351). One job, in many steps (FD-046): the game
data leaves the engine. A new `genie-model` crate holds every table as one `Model` value, each in an `Arc` so a clone shares
it and a write copies only the table it changes; `genie-import` fills it from the `.dat` and the save; `genie-nickel`
evaluates the **build layer** — `builds/158041.ncl`, 345 lines, the build's own hardcoded facts as data: role sets over
class, master, tech and player-attribute ids (517 role names), 27 named id slots (farm 50, town centre 109, gate class 39)
and 254 tuning constants in 37 groups. The layer is *generated* from build 158041's symbol table, and the shape is generated
the other way as well: `contracts/genie.ncl` (1,029 lines) holds Nickel contracts written from the Rust types' JSON Schema
and checked in CI, so the data cannot drift from the types.

What makes it more than a refactor is `89c9f168`, three fixtures that prove the engine asks the layer rather than carrying
constants. Under a layer that gives class 99 the gate's role and class 39 none, the hull pather lets the class-99 object
through its own player's gate and stops at the class-39 one. Under a layer that calls master 99 a farm, a gather on it goes
in master 50's four timed stops. And a **modded stock `.dat`** — the villagers' decay changed, written back and compressed —
loads through `load_bytes`, and a recording's villagers imported with those tables carry the new decay. `514cf90c` adds a
no-filesystem loader for a browser host (`wasm`); `761d29c7` a cache keyed by the files' hashes, the build, the layer's text
and the schema hash — postcard 42.8 MB, decode 0.109 s, against a 0.60 s import, their measurement on their box.

The rest is the same sweep seen from the data side: 28 code sets became enums (`0a61bb54`), the player's kind a four-value
enum of the four the game's factory makes (`88cefdbf`), every `type` in a name became `kind` (`4f9c27fc`), and the `.dat`'s
effects became **one patch table** (`04325bb4`): a tech holds an effect id, not a copy of the commands. Holding the table
closed two gaps that only lacked it — a research gives its *override* effect (+0x62) unless that is −1, and a researched
technology whose override changes gives the new effect at once with no object.

`Zaydme/openaok` (`7e50543e→06a06b03`, 10 commits, 39 files, +916/−99) spent the week on the computer player and the lobby.
`06ba898` answers a blow with the soldiers its orders leave free: a unit on its way somewhere, or attacking what its player
sent it at, is not diverted — the player's orders outrank the AI's reaction — one at a wall or with nothing left is; a
soldier cut off from the attacker's region is not sent; and a blow in the town or on a building sends **all** of the
answerable ones where one elsewhere sends `sn-percent-enemy-sighted-response` percent of them. `7b96f5e` fixes what "in the
town" means for that judgement: its size plus four tiles. `ea7fadb` bounds the drop-site search — a villager whose nearest
drop site has no route records that distance, then considers only sites further out, and with none left stands holding its
load instead of re-searching every tick. `bbb6a14` moves the lobby's fifteen map names into one table compared by letters
alone (`random_map.def`'s "BlackForest" is the lobby's "Black Forest"); `97d6e5d` adds the original's Time Limit
(300–1,500 years) and Score (4,000–14,000) victories to the lobby and the wire format; `181dcc7` widens the settings list;
`5baf93e` is a rendering fix — fire and garrison flags were drawn for every entity with an owner, now only for buildings and
garrison holders.

**Divergence.**

- **D17 — genie now does what D17 asks, one seam further in than we do.** Our rule is that no AoE2 id or meaning lives in
  `crates/`; theirs is that not even the *executable's* constants do: which class is a gate, which master is a farm and the
  1.25 elevation constant are the build's data, and three fixtures prove a moved role moves behaviour. The cost is real and
  I would not pay it — a Nickel dependency, a contracts generator, a symbol-table generator and a file per build. What we
  should take is the *proof*, which is free: one simulation test that changes a content value and nothing else and asserts a
  match outcome moves. Our override tests stop at the data layer (`crates/data/tests/overrides.rs`); `crates/sim/tests/min_range.rs`
  is the only sim test that uses an override at all.
- **D18 — unchanged on both sides, again.** No art, no asset pipeline; both still point at the install.
- **Determinism and the tick — unchanged.** openaok's tick is still ordered and still staggers a group's first blows;
  genie's `world/step.rs` changed 38 lines in this range and every one is a type (`player: PlayerKind`), so the loop order
  U18 is about is untouched.
- **Platform — genie's import now builds for wasm32 with no filesystem.** Not our target (D18 is desktop) and free to
  ignore, but it says their model/import split runs where no files exist, which ours could not say today: our content is
  TOML on disk.
- **Language and licence — unchanged.** Rust AGPL-3.0; C++17/SDL2 MIT with an LGPL-3.0 dat reader.

**The find: the layer's attribute maps name the unit attributes, and our table has 1 and 12 the wrong way round.**

Nothing in either repository aimed at this. `slots.attribute` is the *player*-attribute space, 75 names, and it agrees with
what we recorded from the guide (36 farm food amount, 88 fish trap food, 195 construction rate, 196 spread attribute, 230
trickles, 269 world effect, 288 pasture food). But `crates/engine/genie-model/src/objects/masters/attribute.rs` carries the
*unit* attribute list — 146 constants, each with the game's own name and the exe offset: 0 hit points, **1 Line of Sight
(+0x5d0)**, 8 armour, 9 attack, **12 Maximum Range (+0x828)**, 13 work rate, 14 carry, **23 Search Radius (+0x794)**.

Our importer names attribute 1 `range` (`crates/data/src/techs.rs`: "0 is hit points ... 1 is range (Fletching adds 1), 8 is
armour and 9 is attack") and carries 12 as `other:12`. Fletching adds 1 to all three of 1, 12 and 23 — line of sight,
maximum range, search radius — which is why the guess survived: the archer line's +1 range arrives on the wrong id and is
still +1. Two consequences, both checkable in our own data:

- **Live defect.** Town Watch and Town Patrol (effects 8 and 280) add +4 to attribute 1 for unit classes 3 and 52 — every
  building and every tower. We match `range` for those classes, so researching Town Watch grants towers **+4 tiles of attack
  range** (watch tower 79, class 52, base range 8 becomes 12; the game moves its line of sight from 10 to 14 and leaves its
  range alone).
- **Live gap.** Greek Fire (effect 518) adds +1 to attribute 12 only, for units 529, 532 and 1103 — the fire galleys, range
  2.49. We carry it as `other:12` and match nothing on it, so the tech's entire payload is inert; in the game they outrange
  by a tile.

Sixteen effects add on raw 1 alone (Town Watch, Town Patrol, Tracking, the ages, team bonuses) and two on raw 12 alone
(Greek Fire, and the placeholder 218). The fix is the importer's name table — 1 is `line_of_sight`, 12 is `range` — and a
line of sight the engine then does not use, which is honest for a day; then test-first: a fire galley with Greek Fire
outranges one without, and a watch tower after Town Watch does not.

**Study list.** `builds/158041.ncl` — `slots.attribute` and the `tuning` groups (37 groups, 254 named constants:
`movement.ally_pause 0.1`, `other_pause 0.5`, `stuck_pause 0.1`, `pushed 0.25`; `build.extra_builder 0.33`, `wonder_rate 1.2`;
`damage.higher 1.25`, `lower 0.75`, `relic_boost 1.1`; `garrison.town_bell_reach 625`; `market.food_start 1.15`,
`stone_start 1.3`, `swing 2`); `crates/engine/genie-model/src/objects/masters/attribute.rs` — the unit attribute names, 146
of them, each with its exe offset; `89c9f168` (the three fixtures) and `761d29c7` (cache key and bytes); openaok's
`src/ai/Military.cpp`, `Answerable` and `Answer` (~50 lines) for D94/D95's response rule, and
`src/ecs/systems/WorkerSystem.cpp` around line 1005 with `docs/engine/economy.md`'s "A worker with a load" for the drop-site
search.

**Never copy.** genie is AGPL-3.0, and this week it published a file that looks like configuration and is in fact a
generated slice of their RE harness. The ids and names are facts about the game — its own string table names the attributes
— but the `.ncl` file, its role vocabulary, its generator and the Nickel contracts are theirs. The attribute list is the most
tempting thing either project has produced, 146 lines of `pub const X: Self = Self(n)`, and it is exactly the "it was only a
small function" case: take the number-to-name correspondence and the exe offset as a citation, write our own table from our
own dat and our own reading, do not move their file into our repo. openaok is MIT with an LGPL-3.0 dat reader; `Answerable`
is nine lines and `dropoff_beyond` seven, and what transfers is the *rule* — an ordered unit is not diverted, a failed drop
site is remembered by distance — not either function.

**Open questions.**

- **U21 new — which unit attributes do kind-4/5 commands name?** Answered for the ones that bite by genie's list (1 line of
  sight, 12 maximum range, 23 search radius, 10 reload, 17 building icon override, 22 blast width), and our pack has 1 and
  12 the other way round. The two defects above are the evidence; the fix is queued test-first in `docs/next-step.md`.
- **U19 confirmed, one namespace wider.** The exe's *player*-attribute 195 is `construction_rate` too, and 36 is
  `farm_food_amount`: the resource space and the player-attribute space agree on 36, 88 and 195, and only the *unit*
  attribute space has a 195 that means something else ("Initiated Tech Id"). The Spanish bonus is not a coincidence of
  numbering — the same id means the same thing in the two spaces an effect can write to. No change to the fix owed.
- **U20 stands** — no new evidence: base 175, then +75/+125/+175, Chinese +45.
- **U7 gets a hypothesis, not a value.** genie's movement group names the exe's pauses for meeting a body (`ally_pause 0.1`,
  `other_pause 0.5`, `stuck_pause 0.1`, `pushed 0.25`) — the other half of the E1a question: D98a covers the repath, these
  cover what a unit does first. Whether they are seconds or game time is genie's reading, not the data's, so they are a probe
  to design, not a constant to paste. The algorithm is unchanged: one A\* with a cost model.
- **U18 unchanged, fourth week.** `world/step.rs` changed only types.
- **U8** — nothing new; whether the pack carries the names is still ours to decide.

## 2026-11-04 — genie spends a day proving a refactor changed nothing, and the tick's order arrives as a list

**Forty-three commits, 630 files, +27,748/−22,356, and the only two behaviour changes are a bitfield and a `bool` that
became an enum. That is the finding: the discipline is the artefact, and two mechanics facts fell out of it.**

`librematch/genie` (`add94a62→d3890afe`, 43 commits, 630 files, +27,748/−22,356 — much of it a move, the saved world's
load and its 48 tests from `genie-oracle` into `genie-core`; head has since moved one commit on, `910cd74`, crate
metadata). One programme (FD-043) in four sweeps, every commit ending "Bit for bit: ...":

- **T9b** turns every `-> bool` whose name asks no question into an enum of its outcomes, dozens of them (`Payment`,
  `QueueOutcome`, `ProductionStart`, `Research`, `HitEnd`, `OwnerChange`, `RetargetCheck`, `TreeSearch`, `LetOut` whose
  "stayed" is the game's 0, `IdleOutcome` whose "acted" is the game's 6 and "idle" its 5), and the `bool` *parameters*
  become enums of their two choices (`SiteSearch`, `DropMeasure`, `OrderForce`, `TargetRules`, `PopulationTest`).
- **T8** deletes every trait whose second implementation was a test double, and rewrites those tests on real world
  fixtures. `UnitSide`'s 30 methods become `UnitView`'s own; a search's three closures become an `ObjectsRef`; 11
  `unsupported(` sites and 3 `missing_data(` sites go with the trait's default bodies. Their `CODING_STYLE.md` now
  states the rule: *a test double alone justifies no trait*.
- **T16** derives what was written by hand: 81 `Display`, 55 operators, 12 `FromRepr`.
- **T13** moves the load of a saved object and of the world into `genie-core`, because the oracle's import was "a second
  description of genie-core's state" and a field added to `Unit` without its line there started at `Default`.

**The two semantic touches**, both in `world/`: `step.rs`'s `player.sharing` (a `bool`) becomes
`ally_sharing.contains(AllySharing::RESOURCES)` — ally sharing is a bitfield and resources are one bit of it; and
`world_update.rs`'s `file_step` `bool` becomes `ListCount { GoesOn, Again }` — the loop's index does not advance past an
object that leaves, because the list's last object took its slot (the swap-remove). The second is unchanged, and it is
the mechanism U18's finding rests on.

**The week's best accidental publication is `world/schedule.rs`** (lines 20–120): the tick as three ordered arrays —
`BEFORE_PLAYERS` is Commands; `EACH_PLAYER` is Clock, OpenGates, StartWork, Groups, WorldPlayer, **Objects**, NewTiles,
ScoutMap, CloseGates, ClearTiles; `AFTER_PLAYERS` is Draw, Ghosts, Watched, Reseed, Turn, Victory, FrameSeed,
LastRandoms, Vision — with each step's doc naming the routine it ports. It is **DE build 158041's** order (x64 `0x14…`
addresses), not HD 5.7's, so what transfers is the shape; HD's own order is unverified and is the thing to look for in
our corpus before anyone treats the list as ours.

**The mechanics, out of the "what the real side showed" lists the test rewrites produced** — the most informative part of
a refactor week:

- **Search radius is measured from the footprint, and it is not attack range.** A tower's search radius counts from its
  footprint; a stand-ground leash counts from the unit's footprint; and a soldier standing ground **attacks only within
  its weapon range** — it finds an enemy 4.5 tiles off and leaves it. Attribute 23 is search radius (U21's table); it is
  a different number from attack range and obeys a different distance.
- **A capture flag reaches the unit AI only through the sight registry**: an object outside it is never taken by sight.
  `CaptureKind` is 0 none, 1 by sight, 2 again, 3 livestock; `TileSight` is unknown 0, explored `0x80`, seen `0xf`;
  `TransportMode` is new −1, move 0, work 1; `UnitAiKind` is only *constructed* for 2..=0x13 and its default is Soldier.
- **The shore test aliases zones by their low byte**: the transport's "near" test is given the zone's low byte, so zone
  256 aliases zone 0 — genie proves it with a checkerboard of one-tile patches. A transport's shore point is the last
  water tile on the path to the land, and a tile below the map's west edge reads as land (terrain 0).
- **What a save does not hold**: the load *builds* the objects-in-sight registry, the hunted animals' origins and the
  watched (ghost) lists, and stops every player at the load (`watch_at_load`); the save carries none of them
  (`world/load/world/loaded.rs`).

**The gather search is the live divergence, not a note.** `gathering/gather_search.rs` (lines 386–500) is the contract of
`FUN_140c49760`: a breadth-first walk from the unit's tile, over tiles the player has **explored** and the unit can
**stand on**, out to the unit's **line of sight + 5** (distance counted 1.4 per diagonal step + 0.61, truncated), its
queue kept sorted by distance; a candidate must hold an amount, auto-gather as the kind and not be the AI's current
target; and **at most 30 objects are reach-tested** (`const TESTED: i32 = 30`, the exe's `0x1e`) before the best fallback
wins, even if something closer was never tested. With a drop site the origin moves: the queue sorts from a point 0.75 of
the site and 0.25 of the unit, a first pass starts from the site's **footprint** tiles reaching the site's LOS + 10, and
if it finds nothing a second pass starts from the unit at LOS + 5, carrying the first pass's 30 tests on.

Ours is a global distance sort with no bound: `Sim::nearest_drop_site` (`crates/sim/src/lib.rs:2657`) takes the nearest
own building by squared distance, and the scripts' `nearest_resource` (`crates/sim/src/script.rs:624`) sorts every node
of a kind after a `can_reach` **on each of them** — the full path search per candidate that once cost 37× the rest of a
run (`nodes_of_slot`'s doc, `crates/sim/src/lib.rs:1895`). So the game's rule answers two questions we answer differently:
*what is inside this villager's sight* (nothing → nothing, here → the far side of the map), and *how much work is one
search allowed* (30 reach tests, here: every candidate). Recorded as **U22**.

**Divergence, on the axes that matter.** Engine/content boundary (D17): unchanged — their build layer still holds what
the exe hardcodes, and this week added nothing to it. Asset pipeline (D18): nothing, either side. Tick: their fix is a
declared schedule with the routine per step, ours is a Rust loop with our own order; the schedule is DE's, so the
difference is now nameable per step but still unmeasured on HD. Platform: no change (wasm already there). Licence and
language: unchanged, AGPL-3.0 and Rust.

**Study list.** `crates/engine/genie-core/src/world/schedule.rs` lines 20–120 — the three arrays and the routine behind
each step, twenty minutes. `crates/engine/genie-core/src/gathering/gather_search.rs` lines 386–500 — the search's full
contract and its four constants (`30`, `LOS+5`, `1.4`/`0.61`, `0.75`/`0.25`), the most useful page either project
published this week; then `gather_search/passes.rs` for the queue's sort. `crates/engine/genie-core/src/world/load/world/loaded.rs`
— what a load builds that a save does not hold. `world/world_update.rs`'s `file_step` — U18's mechanism in thirty lines.
`CODING_STYLE.md` §5 and §7 — "traits as capabilities", "parse, don't validate", "collect's target type chooses how a
walk with errors ends": their rules are adapted from two published essays (Endler's *Thinking in Traits*, King's *Parse,
don't validate*), so read the essays, not their file.

**Never copy.** genie is **AGPL-3.0**. This week's temptation is a doc comment: the *numbers* in `gather_search.rs` are
facts about the game (the exe's `0x1e`, the LOS + 5 reach, the 1.4-per-diagonal measure), and the *file* —
`Pass`, `SearchSite`, `ResourceWorld`, its prose and its order of tests — is theirs. The schedule's step order and the
routine addresses are facts; the enum names, their docs and the three-array shape are their transcription. `CODING_STYLE.md`
is theirs twice over: it condenses two essays and a house style. Cite the correspondence, write our own table from our own
data, and do not move any of it into `crates/` — the "it is only a small function" case again, this time for a search.

**Open questions.**

- **U22 new — how far, and how hard, does the game look for a resource?** LOS + 5 from the unit, explored and standable
  tiles only, at most 30 reach tests, and from a drop site a footprint-seeded pass at the site's LOS + 10 before the unit's
  own. Our drop-site and script searches are unbounded distance sorts. The cheap half (a bound and a cap) is also the
  performance half; the expensive half is the two-pass site search, which changes which tree a camp serves — the rule the
  2026-11-03 step touched from the other side. Queued test-first in `docs/next-step.md`.
- **U18 stands, fifth week.** `world/step.rs`, `world_update.rs` and `schedule.rs` all changed this week; the loop's order
  did not (a `bool` became `ListCount`, a `bool` became a bitfield test). The schedule now names every step of the tick,
  which sharpens the question rather than answering ours: their order is DE 158041's, and HD 5.7's `BaseWorld::update`
  has not been read.
- **U21 unchanged** — nothing new on attributes 1 and 12; the two tests queued on 2026-11-03 are still owed, and this
  week's "search radius counts from the footprint" is about attribute 23, not either of them.
- **U19, U20 unchanged.** **U8** nothing new. **U12** unchanged (no step interval in this week's diff; 20 Hz still their
  number, and still DE's).
- **U7** no new value; the movement pauses named on 2026-11-03 are still their reading.

## 2026-11-05 — the inside of an object's step has an order, and the game's AI ships as readable rules

**Thirty commits since the head named last time (`910cd74→49222223`). Two-thirds are the refactor's tail — the last
single-letter bindings, one error type, a clippy gate — and the rest is a new programme, FD-001-D26, which compares one
routine at a time against its decompile and ports it whole. The tick's shape did not change. What changed is that the
*inside* of one object's step can now be written down as a sequence.**

- **T17–T20** finish the refactor: every check returns what it found instead of looking it up again, every crate's error
  is one `GenieError` behind one `GenieResult`, about **10,370 single-letter bindings** take speaking names (that diff is
  most of the week's line count), and a clippy gate now refuses one-letter identifiers. Still every commit ending "Bit
  for bit".
- **FD-043** gives objects their own masters: the import reads an object's own and successor master records, a target's
  master through its spatial record reads its own first, the capture flag becomes **one column** (`+0x924` is the
  seer's), and a BUILD's foundation keeps its desolid copy.
- **FD-001-D26**, eight commits, each a routine: the combat setup (`FUN_14121df60`) as one routine for units and
  buildings alike; `TRIBE_Combat_Object::update`'s start and the charge's refill; the snow flag's writers; a new unit's
  default task; the hunter's found farm; `ClosestObject`'s workers cap and unbuilt-farm test.

**The finding: a per-object order.** `world/after_step.rs` (125 lines, new) names what follows an object's step, and it
is a pipe, not a set: the step → the faith's regeneration → the charge's refill → the passive abilities → the hit-point
powerup clamp → a building's production → the changed tiles handed to the planners. And where the combat update itself
sits depends on the object: a **unit's** update starts with it; a **building's** runs it *after* its own gate,
completion and garrison steps. That is a sub-answer to U18: the order *between* objects is the divergence we know, but
the order *inside* one is a second, smaller and testable one — our `Sim::step` decides intents in one pass and has no
per-object pipe at all.

**Facts that fell out, worth having.**

- **Reload is one function** (`combat/reload.rs`, 49 lines): the master's reload plus the object's stinger, minus its
  powerup, zero below master type 60. Two things we do not model: a per-object stinger and a powerup subtraction. Ours is
  the dat's reload, tech-scaled — the same shape, with the per-object half absent.
- **Faith is an attribute at 100**: classes 18 and 53 hold attribute kind 34 there, regeneration adds the master's reload
  × dt each update, a master with a conversion task uses the player's attribute 282, and a monk's 1.6 refills it in
  62.5 s. The **charge** starts at the master's maximum, not 0, and refills at its `recharge_rate`.
- **A salvage pile's decay timer** is the player's attribute 65 × 1000 ms; **snow is 0/1/2**, not a bool, and a farm's
  death spawn inherits 2 where a built building's death takes 1 back.
- **A new unit's default task is its master's**: livestock's Artifact (107), a bird's Fly (10), a Make (21), else
  nothing.
- **The work command's last byte is retargeting** (`Work::disable_retargeting`), not the carried-resource test genie had
  read it as; `+0xa14` is the order's source (1 in the constructor, 0 after a failed town-bell return). Their audit found
  their own misreading. A byte's meaning is a hypothesis until its call site is read.
- **Player attributes do not stop at 210**: 65 salvage decay, 98/164/246/247/248 paid-cost counters, 249/250 idle
  villager time, 256 the speed-up range, 282 a converter's faith rate. U8 named the dat's 211-value array; the same
  numbering continues into engine counters the dat does not carry.
- **`ClosestObject` filters by a workers cap** ("Too many workers") and, for a search of state 0, passes only a farm that
  has workers. That is the unit/building/livestock search, not `ClosestResource` — U22's contract is unchanged — but the
  idea is the same one search over: a node at its worker limit is not a target.

**`yanfengliu/aoe2`** (42 commits, `61758598→45a76681`, 217 files, **MIT**): DE building armour, DE's Dark Age AI economy,
and DE's selection and command card, each with the project's review rounds recorded as commits. Two things transfer;
neither is a number.

- **Their building-armour rewrite lands on the rule we already have.** Every hit is per class (Building, Stone Defense,
  Standard Building, Wall & Gate, Castle), a class the target lacks does nothing, and a hit floors at 1. Our
  `damage_between` does exactly that with the dat's own class ids and `armour_missing_sentinel`. Their "an Archer takes 1
  off a House" is a DE figure, not 5.7's; what transfers is the confirmation that per-class attack and armour with a
  floor of one is the game's shape — already ours.
- **Their AI begins in the install, not in the binary.** Work 141 reimplements DE's own scripted AI
  (`resources/_common/ai/Promisory`, from the 2026-10-06 install) as TypeScript rules with named instruments. **Our
  install ships the same class of file**: `Age2HD/resources/_common/ai/` holds 40 files, 39 of them `.per` — 376 KB of
  `(defrule … => …)`, 2,238 lines of economy rules alone. `Economy/Dark Age.per` trains villagers under a Loom gate at
  12 and ages up at 28; `Farming.per` and `Low-pop Villager Distribution.per` sit beside it. An AI for this engine has a
  content source we own, with no RE and no reimplementation to copy.
- **Their tick is 100 ms**: a year is five seconds and 50 ticks, and their own plan prices a 2 s reload at 20 ticks. A
  third choice after genie's 50 ms and openaok's 16 ms — three ports of two games at 50, 100 and 16 ms is more evidence
  for D16, that the tick is a quantisation of the feel rather than the feel.
- The rest is divergence without a lesson: a hand-pinned DE dataset in `design/stats/*.csv` (their engine has no dat
  reader; ours is authoritative by D5, so their values must never reach `config/`), a TypeScript browser engine against
  our Rust one, and a process that commits its own review rounds.

**Divergence on the axes.** Asset pipeline (D18): nothing, either side. Engine/content boundary (D17): genie's build
layer grew *object state* (charge, faith, idle time, speed-up), not new shared rules; aoe2's AI is rules in code where
ours could be rules in the pack — and the scripts already exist. Tick: as above, and unchanged in both. Platform,
licence, language: unchanged.

**Study list.**

- genie `crates/engine/genie-core/src/world/after_step.rs` lines 30–125 — the phase order after a step, the closest
  thing either project has to the inside of a tick we do not have.
- genie `crates/engine/genie-core/src/combat/reload.rs` — 49 lines, one function, the whole of a reload.
- genie `crates/engine/genie-core/src/map/spatial/closest.rs`, `closest_kept` (~150–210) — the workers cap and the
  unbuilt-farm test, and how a filter reads a world it may not hold.
- our own `Age2HD/resources/_common/ai/Economy/Dark Age.per` and `Farming.per` — the original AI's rules, an hour, no
  binary needed. A design input for whenever an AI step is scheduled, not a step now.

**Never copy.** genie is **AGPL-3.0**. This week's bait is `after_step.rs`'s doc comments and the `FD-001-D26` audit
prose: the routine addresses (`FUN_14121df60`, `+0x644`, slot numbers) and the phase order are facts about the game, but
the code, the tests, the split of files and the prose are theirs — and the prose is unusually dense, which makes it the
easiest thing to lift by accident. aoe2 is **MIT**, so code may legally cross, but its `design/stats/*.csv` is DE's
numbers hand-transcribed: the licence does not make a value true, and importing it would put the wrong game's constants in
a 5.7 pack. The `.per` scripts in our install are *read*, not shipped — quoting them into `config/` would redistribute
the game's own content, which is the same rule as the art.

**Open questions.**

- **U18** gains the per-object phase order above; the order between objects is still DE's and still unread on HD. **U22**
  unchanged, with the caution that `ClosestObject`'s worker cap is a neighbouring search, not this one. **U12** is now
  three numbers (50, 100, 16 ms) for two games, and 5.7's own rate is still unmeasured. **U21** unchanged — nothing new
  on attributes 1 or 12. **U19, U20, U7, U8** unchanged.

## 2026-11-06 — genie writes down what the game's hash order costs, and aoe2 shows the install's AI is a baseline, not a gospel

**`librematch/genie`** (16 commits, `49222223→58a360a6`, **AGPL-3.0**): the FD-001-D26 grind continues through DE-only
combat machinery; the more useful half of the tick is one commit about determinism.

- The ports are the 2013 game's, not ours: auras and the powerup update (`FUN_141204a10`, `combat/aura/`,
  `combat/powerup.rs` 599 lines), the stingers (`combat/stingers/`, ~1,200 lines — a hit's timed burns and slows), slot
  22's kill credits, `lockdown.rs`, `hp_transforms.rs`, `task_change.rs`. 5.7 has no auras, no stingers, no powerup
  columns, so nothing here is a 5.7 mechanic. What transfers is an *order*: `world/after_step.rs`'s `finish_own_update`
  now reads regeneration → charge refill → passive abilities → **powerup update → stinger update** → the hit-point
  clamp → a building's production. Two phases are inserted where the 2026-11-05 note had the clamp follow the
  abilities directly.
- **`adfce951` is a rule set, not a port.** `CODING_STYLE.md` §12 gains four bullets: the simulation holds no `HashMap`
  or `HashSet` (`clippy.toml`'s `disallowed-types` fails the build); a container the game walks that is keyed by **game
  data** is ported by its MSVC hash order (`math/msvc.rs`: FNV-1a over the key's bytes, `hash & mask`, a new key in
  front of its bucket's elements); a container the game keys by an **address** has an order no process repeats — *"the
  game's own replay included"* — so the port either walks it in a fixed order and tests more than one, or takes the
  order the game gives most often (each address key as if alone in its bucket, i.e. insertion order); and those rules
  are what let genie play one game beside the game's own clients.

**`yanfengliu/aoe2`** (72 commits, `45a76681→513f3172`, **MIT**): two-thirds is work 142, DE's command-card keys
(military card, every building's card, Space/Home/zoom, go-to and select-all, twenty control groups) — UI parity with no
engine lesson, plus work 143's CI sharding. Two things transfer.

- **The install's AI is now a measured method, not an idea.** Work 144 M2 (`src/game/simulation/aiDarkAgeBoom.ts`, 219
  lines) reimplements DE's Dark Age boom by citing the installed scripts line by line (`units.per` 293–376,
  `gatherers.per` 79–97, `buildings.per` 4216–4260, `const.per` 4570–4611), and **the scripts lost when followed**:
  DE's Feudal farm count and its seventh Dark Age farm were tried and dropped because each cost Ages in self-play. So
  the install's AI is a source of numbers, and the A/B is what decides — D5's rule for the dat, applied to the AI.
- **Their judging discipline is the transferable part.** AI changes now run five seeds on each of five maps (55
  seat-records, `scripts/selfplay-ab.mjs`, deterministic) because a one-seed judgement had passed a change that lost on
  the others. Our `boom_probe.rs` is the same class of test on one seed.
- **Shared gathering is a cross-check on two of our rules, and their defect is one we already guard.** DE's text names
  a worker limit for the **Farm alone** (strings 26149, 26895, 44433): a tree, carcass, mine or bush takes any number of
  the human player's villagers, a Farm takes one, and an extra stands idle. Ours already does both — `lib.rs:7655`
  "One farmer a farm" (owner, 2026-11-04) and two villagers on one stump (`whole_units.rs:133`). Their root cause is
  the interesting one: a herdable walked onto the villagers' cell, their path search **refused a blocked start**, every
  approach and drop-off search from that cell failed, and the villager idled beside the sheep it was ordered onto. Our
  `short_range` pins exactly that (`the_start_tile_is_not_a_wall`, `short_range.rs:186`) and `find_path` documents the
  same exemption, so the class is guarded in both searches — a shipped failure, not a hypothetical.

**`Divy1211/AoE2DE_UGC_Guide`** (2 commits): one documentation correction — the trigger effect "Freeze Object" is
**Stop Object plus stance No Attack**, not a movement lock. Triggers are scenario-only and not in `crates/sim`, so
nothing to act on; recorded because the old text would have been wrong if anyone wrote the effect from it.

**Divergence on the axes.** Asset pipeline (D18): nothing, either side. Engine/content (D17): genie's build layer grew
DE combat state, not shared rules; aoe2's AI is still rules in code where ours could be rules in the pack — and work
144 is now the worked example of turning a `.per` script into numbers. Determinism: genie's new rules are a refinement
of our constraint 3 and evidence *for* it (below). Tick: no new number. Platform, language, licence: unchanged.

- **Our constraint 3 already holds, and genie names the part we did not have.** `crates/` holds no `HashMap` or
  `HashSet` at all (grep, 2026-11-06), and `determinism.md` already demands iteration by entity id. The addition is
  that in the original some orders are **not reproducible by anyone**, because the key is a pointer — the strongest
  evidence yet that "bit-exact HD" is not well-defined in those places, which supports D16's fixed-order, seconds-not-
  ticks design rather than undercutting it. Cost of adopting: nothing. One sentence belongs in `determinism.md` when
  and if 5.7 evidence arrives; DE's is not 5.7's.

**Study list.**

- genie `CODING_STYLE.md` §12, the four hash bullets (~645–665), and `crates/engine/genie-core/src/math/msvc.rs`
  `MapHash` (~340–405) — an enum and a ten-line `insert_in_bucket`, the whole of an order that no client repeats.
- genie `crates/engine/genie-core/src/world/after_step.rs` 88–125 — `finish_own_update`, with the two inserted phases.
- aoe2 `docs/work/144_ai-dark-age-boom/plan.md` (285 lines) and `src/game/simulation/aiDarkAgeBoom.ts` — how a `.per`
  script becomes numbers, which of them were tried, and which lost.
- aoe2 `src/game/simulation/bridge/gatherCarryOn.ts` and `toResourceStep.ts` — the Farm-only worker rule and the
  blocked-start fix, readable under MIT.

**Never copy.** genie is **AGPL-3.0**. This tick's nearest miss is `math/msvc.rs`: porting MSVC's `unordered_map` is
exactly the "it was only a small function" shape — an enum, a hash, a bucket mask and a ten-line insert — and it is
theirs. The *facts* (FNV-1a over the key's bytes, `hash & mask`, insert before the bucket's first element, address keys
unordered) are facts about MSVC and the game and can be re-derived; the file, its names, its tests and its prose do
not cross. The same for `stingers/` and `aura/`: dense enough to translate wholesale, and none of it 5.7's. aoe2 is
**MIT**, so code may legally cross, but `aiDarkAgeBoom.ts`'s numbers are **DE's script figures**: they must not reach
`config/`, exactly as their `design/stats/*.csv` must not.

**Open questions.**

- **U22** — `gathering/closest_resource.rs` moved (+100 −28) but only to parameter structs (`SoughtResource`,
  `Gatherer`); the search's contract is unchanged, so the 2026-11-05 reading stands. The caution sharpens: DE's own
  text names a worker limit for the **Farm alone**, so `ClosestObject`'s workers cap must not become a general
  per-node cap when the resource search is written.
- **U18** — the order inside one object gains two phases; the order between objects is still DE's and still unread on
  HD 5.7.
- **U12** — no new number: still 50, 100 and 16 ms for two games, and 5.7's own rate unmeasured.
- **U5** — genie's new `movement/top_speed.rs` (570 lines) derives a unit's top speed from the master's speed at slot
  `0xe8` plus powerups and stingers. That is DE's stack; 5.7's speed stays `animation_info.speed`, so this is not an
  answer, only the shape DE gave the same question.
- **U21, U19, U20, U7, U8** — unchanged.

## 2026-11-07 — aoe2 spends a day measuring DE's AI and two of three rules lose; DE's default speed is 1.7x

**`yanfengliu/aoe2`** (23 commits, `513f3172→d6212a55`, **MIT**, all on 2026-11-06 between 09:24 and 22:39 UTC). Five
works opened in one day, three of them ports of DE's installed AI scripts, and the shape of the day is the finding: **the
study, the A/B and the refusal are now one routine**, and two of the three rules that were measured were dropped.

- **Work 147, the computer's spending** (`docs/work/147_ai-spending/plan.md`, 364 lines). M1 read DE's economy AI out of
  `Promisory/*.per` with line-level citations — the escrow's two-pass hold (release everything, flag each want, add every
  still-wanted item's cost, hold the sum, so the army spends only what is not held, `escrow.per` 1–3375), the buildings'
  one-slot queue (`buildings.per` 11918–11939), the headroom rules for Houses, and the flush's wood buffers. M2 shipped
  the buffers as v0.3.274. M3a then built DE's *whole* farm model and **did not adopt it**: DE's count is `maxfarms`, the
  split's food villagers less those on sheep, forage, hunt and fish (`init.per` 1660–1671), so a seat with 15 food
  villagers wants up to 19 farms, and in the lab the farms took the wood of the Siege Workshops (46→39 seat-seeds), the
  Monasteries (46→43) and a producer floor went red. Their own diagnosis is the useful half: the count is DE's *split's*,
  and they keep their own split from the Feudal Age, so the count cannot land alone.
- **The instrument is now stricter than the rule, and it is the transferable part.** A change is judged on **counts over
  50 seat-seeds per configuration** against a **noise floor** (arm A replayed on seeds 5–9), not on medians: dropped when
  an Age or a building count falls beyond the floor, and every per-seed loss traced and named — coastal#4 owner 1's army
  waited on its farms, a raid took 19 of 40 villagers, and it lost its Monastery and its Castle. P1 under it: two-farm-
  floor breaches 662→403 and 536→342, Siege Workshops 33→36 and 44→46, Ages +5/−2, kept with the losses named.
- **The walk probe gives our own economy a number it did not have.** Their AI builds one Lumber Camp a match; sampled
  every 250 ticks, its lumberjacks spend **37% of their samples gathering in the Feudal Age and 23% in the Imperial**, with
  the distance to the nearest drop site growing **8.6→17.4 tiles**. DE builds another camp whenever the nearest wood is
  more than 5 tiles from its nearest drop site (`buildings.per` 2173–2189; the first at 10 tiles, 2232–2244). They
  measured that rule before (work 141 M2a) and **dropped it**: a lumberjack whose woodline ran out walked past the enemy
  Town Centre, and 83 villagers were lost, 80 of them under its arrows.
- **Work 150 M1, DE's map sizes** (docs only). Sides Tiny 120 … Ludicrous 480 (`I/scaling.inc` 1–15); Arabia's ring puts
  the two Town Centres 77–82 tiles apart on Tiny; the start area (3 villagers and a Scout at square distance 5, 5
  stragglers at 5, sheep at 8 and two pairs at 22, berries 6 at 12, gold 7 at 12 and 4 at 22/28/46, stone 5 at 16, boar 2
  at 18, deer 20–40, woodlines 15–21, 5 relics, 18 gold tiles of 800 a player). Measured on their engine: DE Tiny costs
  **1.9× the gates' match and 4.5× on the live path, 2× the heap, 6.4× the save** — and the growth is not pathing (0.1–0.5
  ms a tick early) but a full render-projection rebuild, 68.5% of a late tick.
- **Work 149, DE's speeds** (v0.3.275): Slow 1.0×, Casual 1.5×, Normal **1.7×**, Fast 2.0×, starting on Normal; the
  multiplier stays **presentation-side**, and saves, replays and every tick-counted datum are untouched.
- **Work 151 M1, DE's training rules** (docs only): every train goal is reset each pass (`units.per` 8–71) and re-set
  only by a rule that gives a reason; `milunits` splits the reasons into the "usual" family (counters scaled by the
  target's class counts, deficits, per-civ plan goals) and the flush family (`units.per` 9145–9540); `siegereq` holds
  every main line from the Castle Age at population 190 until the siege quota stands. So DE has no default unit before
  the Imperial Age. Design only, M2 waits on their coordinator.
- Works 146/148 (selection capped at **60**, the group panel, the production queue) and 152 (economy research, a stub) —
  UI and a plan; no engine lesson.

**Divergence on the axes.**

**Tick and determinism: they reach D16 independently.** The speed multiplier is presentation-side and every tick-counted
datum is untouched — a shipped project arriving at the split D16 records, which costs us nothing because it is what we do.
Their 1.0× is 10 ticks a second, so DE's Normal is 17: a fourth rate for U12 (after 50, 100 and 16 ms), and still not
5.7's.

**The 1.7× matters twice, and both are new.** (1) *Oracle*: any wall-clock interval taken from DE at its default —
a reload, a gather trip, a unit's crossing — is **1.7× too fast** for HD. U12's capture test and U5's crossing test must
name the speed setting and divide by it, or they will measure DE's pace and call it 5.7's. (2) *Feel*: if HD's own
default is the 1.0× baseline (not established by anything read here), then a sim that reproduces HD plays **41% slower**
than the game a DE player calls Normal, and that is the pace the owner's memory of "the AoE2 feel" is calibrated to. The
second is a question for the owner, not a finding, and I would put it before any pace calibration rather than after.

**Engine and content: we are already where they are going, and it shows.** Our AI is a rules file (`config/ai/base.toml`,
D94); theirs is three new TypeScript modules in one day (`aiFlushBuffers.ts`, `bridge/systems/aiFlushBufferPhase.ts`, the
retained `aiFarmModel.ts`), each a pure rule plus a phase that reads a seat once a decision. Theirs is tested, cited and
readable; ours can be A/B'd without a build, which is the cheaper side of that trade for exactly this shape of rule and
the reason D17/D94 exist. But it also means our camp rule is written as ours and not as DE's: `config/ai/base.toml:80`
asks for `no_building = "lumber_camp"` at ten villagers, i.e. **one camp a match — the shape they have just measured as
half their wood income**. The mechanism transfers; the magnitude does not (DE's woodlines on a 120×120 map, ours on a
64×64), so the number to get is ours, and no probe of ours reports a villager's share of time spent gathering while
theirs does.

**Map geometry is content, and ours is 64×64 against HD's 120×120 floor** (`config/map.toml`). Not a decision change —
bounded scope, and the owner has priced fidelity — but the DE table is the wrong table for us, and our own install says
so (§"Our own install, same question" below). What transfers is the method and the price: 4× the cells cost that engine
1.9× on the gates' path.

**Licence.** Unchanged: MIT, so their code may cross legally, while every AI number in these three works is a DE
`Promisory` figure and may not.

**Study list.**

- `docs/work/147_ai-spending/plan.md` — the drop rule, the noise floor, the spend and walk probes, M3a's refusal in full.
  If only one thing is read this week, this one.
- `docs/work/150_de-map-size/plan.md`, the section "DE's maps, sourced" — the start-area table with `I/*.inc` and
  `Arabia.rms` line numbers, and the measured price of four times the map.
- `docs/work/151_ai-train-reasons/plan.md`, items 1–8 — DE's whole training rule set and the `milunits` split: what a
  "rules in the pack" version of DE's AI would have to carry, if that is ever wanted.
- `src/game/simulation/aiFlushBuffers.ts` and `bridge/systems/aiFlushBufferPhase.ts` — one DE rule as a pure function
  with its citations, plus the phase pattern around it (MIT).
- `scripts/selfplay-ab.mjs`, `scripts/selfplayAuditMatch.mjs` — the A/B instrument with its noise floor; the method is
  the asset.

**Our own install, same question, different answers (read this tick).**
`Age2HD/resources/_common/drs/gamedata_x2/Arabia.rms` states 5.7's start area directly, and every number differs from
DE's table: town centre at 0 and villagers at 6 (171–183), scout at 7–9 (186–191), berries 6 at 10–12 (238–248), near gold
7 at 12–16 (252–263), medium gold 4 at 18–26 (267–278), far gold 4 at 25–35 (282–293), near stone 5 at 14–18 (297–308),
far stone 4 at 20–26 (312–322), sheep 4 at 9–11 and 2×2 at 14–30 (325–343), deer 3–4 at 14–22 or 23–30 (345–361), boar 1+1
at 16–22 (367–382), wolves 2 at 30–40 (386–397), player lands `land_percent 25`, `base_size 9` (25–36). That is the
cleanest demonstration yet that a DE number is not an HD number: the two Arabias are different scripts, not the same
script with different tuning. The map *sides* are not in the script (only the `TINY_MAP`/`SMALL_MAP`/`LARGE_MAP`
branches), so 120 stays DE's figure for HD until a save or a scenario is read — U23.

**Never copy.** aoe2 is MIT, so the code is not the hazard this tick; the numbers are. (1) Every AI value in these
commits is a DE `Promisory` script figure — the buffers 85/95/225 (and 65/75/79/82/86/235 by civilization),
`farmmb-cost` 209/215/235, `maxfarms`, the escrow's sums — and `config/ai/` is exactly where our own numbers live, so
none of them may cross into it, the same rule as `design/stats/*.csv`. (2) The `.per` files and DE's string tables are
the game's own text, read for facts. (3) The map table is DE's install's geometry, and our install's differs at every
line, so copying it would be wrong as well as unlicensed. Nothing here is the "it was only a small function" shape —
the rule-as-pure-function pattern is architecture, and patterns are not code — but the per-civilization tables are data
and stay out.

**Open questions.**

- **U12** — the 1.7× caution above; no new rate for 5.7, still 50, 100 and 16 ms for two games.
- **U22** — the contract is unchanged and the farm-only cap caution stands. One boundary to settle before the bound is
  written: how the opening trips get their target. HD's Arabia stands its nearest gold 12–16 tiles out and its villagers
  6 tiles out (`Arabia.rms` 183, 259–260), so a strict LOS + 5 search from a villager's own tile is not what assigns the
  first trips; whether 5.7 gives them by the scenario is unread. The test to avoid is one that stands a villager at the
  Town Centre and expects the far gold, which would be measuring a question the game does not ask.
- **U23 (new)** — **what are 5.7's map sides, and how far apart does Arabia's two players stand?** The scripts hold the
  size *branches* but not the sides, and our own map is 64×64 (`config/map.toml`). Answer: read width and height out of
  `Age2HD/SaveGame/Random_map.aoe2spgame` (and a `.scx` from `resources/_common/drs/gamedata_x1/`), test-first in
  `crates/data`, where the save and scenario headers are already parsed. The replay in `SaveGame/` carries a real HD 1v1
  if the save is not conclusive. Not blocking the sim; blocking any claim that our maps are HD-shaped.
- **U7** — their measurement is a cost *shape*, not an algorithm: 0.1–0.5 ms a tick early on a 120×120 map, 4.2 ms
  mid-battle on a 60×36 one, so fights and not distance drive the search. One measurement of ours would say whether the
  same holds, and it is cheap while the acceptance run already counts repaths.
- **U18, U19, U20, U21, U5** — unchanged. U20's 250 in `config/economy.toml:44` is still the recorded defect (175 base,
  +75 per Horse Collar); nothing this tick touches it.

## 2026-11-08 — the dat can draw the Town Centre's ground, and a frame here costs 1.1 ms

Sixty-three commits across the three projects that moved. One is engine-shaped, and it hands D76 the datum the mask was hand-written from; the others are a review sweep, a rendering night and a performance fix.

**librematch/genie, 48 commits (2026-11-06 04:05 → 2026-11-07 16:08 UTC).** Two arcs. The first, 04:05–17:30, is a review sweep with no behaviour change: `use super::` paths gone, one constant error per repeated reason, enums in place of mode booleans, constants in place of `LazyLock` statics (no global state in an engine crate), the pathers' grid reads made total, and — the one item worth an hour — `fmath::sqrt` in place of the standard library's. The game's `SQRTSS`, `MINSS` and `COMISS` treat NaN as unordered and quiet it; Rust's `f32::min`, `<` and `f32::midpoint` do not, so the volley's spawn point and the visible-units box now call portable copies and pin the special values bit for bit (`crates/engine/genie-math/src/fmath/tests.rs`).

The second arc, from 18:21, is DE's garrison and container semantics ported whole: villagers and raiders counted in and out of a building, nested containers (a unit with units inside), the let-out through the building's task finder, relics and livestock counted in and out, a monastery's relic goods paid each whole second, the garrison's heal and the villagers' repair at the owner's cost, the speed-up building driven by attributes 255–261, a farm's folwark bonus taken off its Make in the next update, a pasture handing its livestock's food to its Make, and the spawn search's later rings. None of this exists in our sim, and the pieces that cost the most work are DE-only content (folwark, pasture, speed-up building), so the arc is knowledge, not a to-do list. **U18 stands**: `world/step.rs`, `world/schedule.rs` and `world/after_step.rs` are untouched in all 48 commits.

**Zaydme/openaok, 10 commits (2026-11-07 21:09–23:33 UTC).** A rendering and scenario night: wonders, Gaia's buildings and a building's age variants drawn; hawks flying above their shadows; a carcass drawn as the animal fell and rotting through its frames; stumps lying for the dat's decay time, three minutes; a felled tree drawn as its trunk; stumps and bodies drawn under whoever walks over them; Black Forest's base forest; a `--place NAME@P` scenario tool. One commit is engine-shaped: `1aa3f147`, "A Town Center keeps units off its back alone, and its other ground is walked". It reads a field we do not: the dat's `obstruction_type`.

**What our own dat says, read this tick** (GenieDatParser, `empires2_x2_p1.dat`, civ 1, 1,333 populated records):

- `obstruction_type` census over populated records: **0 for 654**, 5 for 383, 2 for 257, 3 for 28, 10 for 11. Among records with `radius_x >= 1.0` (records with `radius_x >= 1.0`, 235 of them): **0 for 63**, 2 for 161, 10 for 11 (the mountains).
- Unit **109 (Town Centre)**: `obstruction_type 0`, radii 2.0 → 4×4, and four annex entries — unit **618** (2×2, obstruction 2) at displacement **(1.0, −1.0)**, 619 (3×3, obstruction 0) at (−0.5, 0.5), 620 (2×2, obstruction 0) at (−1.0, 1.0), 890 (radius 0) with no annex.
- The 63 with obstruction 0 are not only the Town Centre: the farm (50), the fish trap (53), all four town-centre age variants (71, 109, 141, 142), the wonder (182, 5×5), gates and their pieces.

So 5.7 states in data what D76 states in prose: a building either **fills** its footprint (2) or **does not** (0), and when it does not, up to four annex pieces name the solid part. Our importer carries neither field — `config/gamedata/units.toml` has no `obstruction` key and `crates/data` reads no annex, though GenieDatParser exposes both at `min_ver 5.7`.

**D76's mask, against the datum.** The hand-written mask is `##..` / `##..` / `....` / `....`: a 2×2 solid block out of 16, which is the same *area* as the dat's 618 and so makes the same three-quarters-walkable claim. The placement is not the same under the natural reading — displacement from the building's centre, `radius` as half-extent — which puts the piece in the 2×2 quadrant at +x, i.e. the right-hand columns of a 4×4 whose rows are anchored top-left, while the mask blocks the left-hand columns. Which pair of rows it covers depends on the dat's y sign; which columns does not. One test settles it (walk a villager across the Town Centre's ground in the game, or read a recording), and it is the kind of question that should not have been answered from a diagram when the data was two fields away. **The general point is the one to keep**: import `obstruction_type` and `building_annex` and `[footprint.*]` stops being hand-authored — all 63 non-filling buildings get their mask from the file, and a wonder stops blocking a footprint it does not fill.

**The corpse lifetime.** openaok's dead units carry a resource storage entry named `kCorpseDecayTime` and lie for it — three minutes for a tree stump. That is a different rule from an animal carcass rotting at its `decay_rate` (food per second until nothing is left), which is the one our `carcass.rs` models. Neither contradicts the other; the first is simply not modelled here.

**yanfengliu/aoe2, 5 commits (2026-11-07 20:12 → 2026-11-08 03:58 UTC).** Three are process (delegation under a fleet policy, a canon sync picking up `FLEET.md`, pinning the retained engine and verifying private compiled runtimes), one compares canonical engine install paths on Windows, and one is the bill for last week's finding: **`perf: adopt selected render invalidation` (work 154)**. `src/game/simulation/bridge/renderInvalidation.ts` keeps mutable projection candidates from entity/component diffs, invalidates only those and the old and new selection before the adapter receives the tick, reclassifies destroyed or reused ids, and writes no simulation state. Their spec gains a line requiring that health, activity and selection changes show in the same completed tick, that input between ticks refreshes immediately, and that rendering never mutates simulation or saved state.

Our own instrument already exists — `crates/view/tests/frame_cost.rs`, ignored by default — and this tick's number is **1,122 µs a frame at 960×720 with 128 entities**, snapshot and rasteriser together: 2% of a 50 ms tick, with the HUD's own reading (871 µs with it against 1,119 without) inside the noise. So yf's 68.5% is a bill we do not have at this scale — their projection ran over a DE-sized map and a full entity list, ours draws a 64×64 map with 128 entities — and adopting invalidation today would buy nothing. What makes that a measurement rather than an opinion is the instrument, and it should be run again once the entity count is in the hundreds.

**Divergence worth naming.**

- **Footprints are data there and prose here.** openaok derives each building's blocking tiles from `obstruction_type` plus the annex list; we hand-write a mask for two roles and block every other building whole. Theirs is better where it matters — it is right for all 63, it survives a new building, and it costs two importer fields plus a generation step. The one thing to settle first is the x-column question above, because a generated mask with the wrong sign is a worse artefact than a hand-written one.
- **Render invalidation is their fix for a cost we measured at 1.1 ms.** Adopting it today would be work without a number behind it. What is worth keeping from their commit is the requirement, not the mechanism: a frame shows the completed tick's changes, input between ticks refreshes at once, and rendering writes nothing back into the simulation. Our `Snapshot::of(&world, ...)` is read-only and built per tick already, so the requirement is met by construction; the mechanism waits for a measurement that asks for it.
- **Windows.** They now test canonical install paths on Windows and pin compiled runtimes; we build and test on Linux only. Their tests are a reminder that "Linux, Windows and possibly macOS" is a build someone exercises, not a sentence.
- **Math portability.** genie's `fmath` week and yf's TypeScript port sit at the same hazard from opposite sides: a from-scratch port that uses the host's libm semantics drifts on NaN. Our sim is fixed-point (`crates/fixed`), so the class cannot occur there — D16 paying for itself, not a gap to close.

**Study list.**

- `Zaydme/openaok` `src/core/Rules.h` (`kOpenGround`/`kSolidGround`, `UnitRules::obstruction`), `src/ecs/Buildings.cpp` (`Hold` and its annex walk), `src/physics/Grid.cpp` (`SetWalkThrough`), `src/verify/TownCenterGroundCheck.cpp` — their one-scenario check of exactly this (MIT).
- The probe above, five lines: `DatFile.from_file(...)`, then `civilizations[0].units[109].obstruction_type` and `.building_info.building_annex` (GenieDatParser, `min_ver 5.7`).
- `librematch/genie` `crates/engine/genie-math/src/fmath/` — the SSE table (NaN quieting, `MINSS`/`COMISS` unordered compares) written as tests. AGPL: read, do not lift.
- `yanfengliu/aoe2` `docs/work/154_render-invalidation/plan.md` and `src/game/simulation/bridge/renderInvalidation.ts` — the invalidation contract and its tests (MIT).

**Never copy.** genie is AGPL-3.0: the garrison arc is DE build 158041's semantics with function addresses, and nothing of it may cross into `crates/`. openaok is MIT, so the licence is not the hazard — the hazard is that `Hold` looks like "only a small function" (forty lines, one loop over the annex list) while it encodes 5.7's field semantics; rewrite it from the dat and a test, not from their file. The dat facts themselves (unit ids 618/619/620, the displacements, the `obstruction_type` values) are facts about our install and may be cited; the three-minute decay is openaok's reading of the dat and enters `config/` only with provenance, like any other value (D5). yf's invalidation is MIT and its *pattern* — diff, invalidate, never write simulation state — is architecture.

**Open questions.**

- **D76** — evidence above: the mask is derivable from the dat, the solid piece is a 2×2 annex at (1.0, −1.0), and the mask's columns are the one-test question. The other 62 obstruction-0 buildings (farm, fish trap, wonder, gates, town-centre ages) are the general case nobody has looked at.
- **U22** — unchanged in contract. One caution sharpens: a Town Centre's footprint is three-quarters walkable by D76's own mask, so "seeded from the site's footprint" is mostly open ground, and the solid piece should be excluded from that seed rather than included by area.
- **U18** — stands; the loop is untouched in 48 commits.
- **U12, U23, U20, U7** — unchanged. U20's 250 in `config/economy.toml:44` is still the recorded defect.

## 2026-11-09 — a roster and a reformat: nothing to act on

Two projects moved, neither on an engine axis.

**SiegeEngineers/aoc-reference-data, 2 commits (`47c35532` → `6d99a1fc`).** Tournament roster upkeep in `data/players.yaml` and `data/teams.json`: CN ZhongSheng's player list drops four ids, team 45 gains 776, and three DE players are appended. One defect of theirs, noted only so it is not mistaken for a source: the appended `Gengar` reuses **id 775**, which the file already assigns, so ids are no longer unique there. We read this repo for published values, not identity tables; nothing propagates.

**Divy1211/AoE2DE_UGC_Guide, 3 commits (`55a8bfcf` → `0e9cd0d7`).** A generator refactor of the XS function reference: `docs/general/xs/functions/functions.py` now emits per-function `###` sections with a parameter table, collapses deprecated functions into `<details>`, and prints the deprecation *reason* where the old code printed `True` (a real defect, fixed). `functions.json` is untouched and both revisions render **289** functions, so the change is presentation, not new facts. XS is DE's scenario scripting language; our target is HD 5.7 and scenario scripts are out of the slice (D15), so even a semantic change would sit on a later step.

**Nothing actionable.** No U-number is touched; D13, D14, D17 and D18 are unaffected.

## 2026-11-10 — a licence notice, and two descriptions that had been mis-copied

One project moved, on no engine axis. **Divy1211/AoE2DE_UGC_Guide, 6 commits
(`0e9cd0d7` → `5d8cdd0e`), three of them content** (the other three are `dev` merges carrying them).

**`4286c734` "Add AI notice and Contributing guidelines" — the one thing worth remembering.**
`AI_NOTICE.md` (three lines) says the repo's docs and code "may not be used, in whole or in part, for
training, fine-tuning, evaluating, or improving _generative_ machine learning or artificial
intelligence models without explicit written permission", and states the content is human-made and
will stay so. `CONTRIBUTING.md` follows it: human-made code only, contributors must be active in the
UGC/ASP communities, issue and maintainer contact before work. This is **not** a licence change —
the repo is still GPL-3.0 — but it is a declared stance about model ingestion of a source we do
cite, and it names **Alian713** as the rights-holder while the repository is Divy1211's and
maintained by KSneijders, so its authority over the whole tree is unclear.

What it changes here: nothing in the rule, and the practice it forces is the one already written
down. A specific page read for a specific fact and cited (U3's damage-class names from
`docs/general/damage_calculation.md`, U8's resource table from `docs/general/resources/resources.md`,
U19's resource 195) is exactly what GPL-3.0 permits and what the notice does not reach; bulk-feeding
the guide into a model context is what it names. So: one page, one fact, cite it — never "ingest the
guide so the agent knows it".

**`9366b3ec` "Fixes function descriptions" — `functions.json`, two `desc` strings corrected.**
`xsChatData`'s description had been a copy of a timer function's ("Gets the time remaining for this
timer in the specified unit…"), and `strToLower`'s claimed it converts to **uppercase**. Both were
prose errors sitting beside correct `name`/`return_type`/parameter ids; the count is still **289**
functions. The guide's prose errs where its ids do not, which is the standing reason U3 asks for its
per-unit "Base Armour of 1000" claim to be oracle-tested before it enters `combat.md`.

**`d11a27b7` "Fixes broken links to the functions page" (closes #44)** — `beginner.md` and
`programmer.md` repoint `../functions/` at `../functions/functions/`, the mkdocs output path. A link
fix, nothing more.

**Nothing actionable.** XS is DE's scenario-scripting language; our target is HD 5.7 and scenario
scripts are out of the slice (D15). No U-number is touched, and D13, D14, D17 and D18 are unchanged —
D14's narrow-borrow rule already anticipated the licence by citing facts rather than copying prose.

## 2026-11-14 — a survey for what the tree was missing, and the filter that kept it honest

Not the scheduled watch: a **question-driven** survey, asked by the owner — *"evaluate the original game and other relevant
open-source projects if they contain other items that are missing in the dependency tree."* Three sources, in the
`AGENTS.md` order, and the findings became `docs/archive/research/dependency-tree.md` §5 (M11-M25), §4 (T15-T17) and §5b.

**The original first.** Two facts about the install did the work. (1) **84 source-file names survive in
`AoK HD.exe`** (assert and log strings) — `act_misl.cpp`, `tact_cnv.cpp`, `tact_obt.cpp`, `group.cpp`, `motion.cpp`,
`trigger.cpp`, `rmm_*.cpp`, `command.cpp`, `player.cpp`, `visible.cpp` — which is a partial map of the engine written by
the engine itself. (2) **104 `.per` AI files** in `resources/_common/ai/`, whose action vocabulary is the game's own list
of what a player can be told to do: `release-escrow` (**1,531 uses**), `sell-commodity`/`buy-commodity` (31 each),
`commodity-buying-price`, `set-escrow-percentage`, `tribute-to-player` (4), `players-stance` (16), `resign` (3),
`idle-farm-count` (8), `town-under-attack` (1). String counts settled the rest: `waypoint` 83, `tribute` 47,
`formation` 42, `trade` 33, `relic` 26, `wonder` 17, `resign` 18, `diplomacy` 13, `follow` 12, `guard` 9, `treaty` 9,
`regicide` 2, `doppleganger` 2 — plus three command names that decide whole features:
`TRIBE_COMMAND_TOWN_BELL` with `TownBell(uId=%d, activate=%d)`, and the market's sell/buy commands.

**`librematch/genie` (DE 158041), read for its structure, not its code.** `docs/ENGINE_SYSTEMS.md` gives the **21 steps of
one tick** and **19 systems**, each with the game's classes and source files — that document is the best index of an AoE2
simulation anyone has published, and it is what turned "we might be missing something" into a list. Two of its findings
**corrected** our own plan rather than adding to it: the random protocol is **11 WELL512a streams reseeded from a frame
seed every tick** (ours are two PCG32 streams, never reseeded — now T15), and there is a **turn** — only the current
player's unit AIs run fully (T16). Its `players/` README also settled the shape of diplomacy, tribute, treason, treaty,
the market, history and the object tracker.

**`Zaydme/openaok` (the 1999 game) as the third rung, and the more useful one for scope.** Its "What works" list is a
complete feature list for the era — random maps from the original scripts, the market and trade carts/cogs and tribute,
garrisons **and the town bell**, monks and relics, docks and transports, **the original AI scripts in an interpreter**,
campaigns with triggers, Wonder/relic/Regicide/score victory, diplomacy and flares and cheats, and lockstep with desync
detection. It is AoK, not DE, so it is the closest published thing to what HD 5.7 should feel like.

**The filter that matters.** genie targets a **later build than ours**, so every candidate was checked against the install
before it became an item: `pasture`, `mule cart`, `empire wars` and `solidify` are **0 hits** in `AoK HD.exe` and are
recorded in `docs/archive/research/dependency-tree.md` §5b as *not* items. `treaty`, by contrast, is real in HD
(`mTreatyLength`, `TREATY_COUNTDOWN_MSG`, `TREATY_OVER_MSG`), and the dat carries `MONK`, `DOCK`, `TCART`, `COGXX`,
`FTRAP`, `KINGX` and `RELIC` — so those are HD mechanics and not later-build ones. **Absence is a finding too**, and a list
of what the game never had is what stops the next session porting a class name from the wrong build.

**Two employment notes.** `genie` is AGPL/GPL-3.0 and `openaok` GPL; nothing here is copied — the systems list is a fact
about their organisation, the ids and counts are facts about our install (D13/D14). And a citation of their files is
written with a `genie:`/`openaok:` prefix, which `tools/plan_check.py` treats as external by design, so the tree's own
path check never mistakes their files for ours.

## The decompilation is not an oracle for movement speed (2026-11-17)

`samuelcaldas/age-of-empires-2-decomp` was cloned and searched for the one question a test needs answered: can a unit's speed
change mid-walk? It cannot answer it, and the search is recorded so the next session does not repeat it.

- **No speed, velocity, acceleration or max-velocity code exists in it.** `grep -ri "maxVel|acceleration|velocity"` over `src/`
  and `include/` returns one hit, and it is the **camera**: `docs/controller_drag_3299f0.md:86,105` describes drag-movement
  acceleration for the view controller.
- **The unit-movement files are stubs.** `src/unit/unit_action_movement.cpp` is 29 lines and `unit_action_movement_ops.cpp` 47,
  both of per-frame calls into `func_XXXXXX` with no bodies; `src/unit/unit_action_build_formation.cpp` is 16 lines and
  `src/ai/tactical_ai_combat_subsystem_controller_formation.cpp` 27. Neither contains a speed.
- **What it does cover** is the zone/spatial layer, part of the AI controller and the action system's plumbing - which is why it
  is the source for the pathing rules in `docs/archive/research/pathfinding-conformance.md`, and not for this.
- Its addresses are **AoC 1.0c / AoK 2.0a / the PS2 ELF**, not HD 5.7 (no licence, all rights reserved: read for behaviour,
  never transcribed). The movement answers in this tree come from `AoK HD.exe` itself -
  `docs/archive/research/movement-in-the-binary.md`, "The maximum forward velocity, read".

## openage on the three pathfinders and on formations (read 2026-11-21)

Found while crosschecking the conformance sequence against online sources. `SFTtech/openage` (GPL-3.0: facts, never code) keeps a
reverse-engineering note that cites the Ensemble postmortem, Pottinger's GDC 2000 talk and the official AoK strategy guide -
three independent descriptions behind one page, which is why it is worth a citation even though it is a sibling project.

**`doc/reverse_engineering/game_mechanics/pathfinding.md`**, verbatim where it matters:

- *"Age of Empires 2 uses three different algorithms for pathfinding plus two obstruction systems."* The high-level one *"uses
  mip-mapping to create a general route across the map. Criteria for the mip-map subdivision is passability. **It ignores moving
  objects, e.g. units or wildlife**, though it takes 'static' object like buildings into account. Whenever a building is
  constructed the pathfinder gets notified and updates the corresponding mip-map chains."*
- *"The other two pathfinders are for short and medium distances. One uses tile-based pathfinding while the other one is a
  polygonal pathfinder that dynamically generates convex hulls. These are used in combat situations or when units cross paths."*

**`.../formations.md`:**

- *"Units within the same formation don't collide with each other when the formation is established."*
- *"Villagers, trade carts and fishing ships will not be part of any formation ... each of them takes their own path."*
- A marching formation is used when the order lands more than **10 tiles** away.

**What this settles for us, and what it does not.** It corroborates the three-solver shape the register carries as P11 and it
settles the direction of P14: a coarse tier that refuses to run when bodies are near is backwards, because the game's coarse
tier runs *and* ignores them (the corpus agrees independently - `FUN_007ee980`'s body has no call to the stander inserter). It
also makes the mate exemption a **formation's**, which villagers never have - our same-tick rule is broader than the game on
both counts. It does **not** give a constant: no radius, no speed, no cost, no mip-map padding, and no statement about HD 5.7's
own build (openage describes the classic engine). Those still come from the install - `docs/archive/research/movement-in-the-binary.md`.

## 2026-11-28 — no-overlap survey: what three OSS projects do against unit↔building/tree/mine overlap

Read 2026-11-28 (raw-file fetch, SHAs unpinned — re-pin before quoting as fixture), for
`docs/reviews/2026-11-28-no-overlap-survey.md`. Facts only, nothing crosses.

- **`Zaydme/openaok` (MIT).** Per-tick per-tile `Traffic` survey of bodies (radius from
  the dat's `size_x`, `src/ecs/Navigation.cpp` `Survey`/`RadiusOf`); search bends round
  *standing* boxes built from each body's own radius, skipping self/target/moving/marching
  (`Route`), mover radius passed separately as clearance (`FindRoute`,
  `src/pathfinding/Pathfinder.h`); movement bends only the walker's own step
  (`KeptApart`, `src/ecs/systems/MovementSystem.cpp`: `need = (b.radius+r)*3/4`, capped at
  the step, never backwards, no cross-entity writes), stops/moves-on/replans (≤4) at a
  taken goal (`OnTheGoal`/`PlaceRound`/`Taken`), arrival by box grown by mover radius
  (`GapAt`). Overlap tolerated to 3/4 radii by comment ("a crowd overlaps a little").
- **`librematch/genie` (AGPL-3.0, read-only).** Search is tile BFS + `standable` mask +
  per-candidate reach test, no radius growth (`gathering/gather_search.rs`
  `closest_resource_at`); movement holds one mesh rect per standing object (box + half
  tile: `shape_rect`/`refreshed_rect`, `pathing/mod.rs` `moved`/`refresh`), removed the
  instant it moves; a kept hit pauses the met unit (ally 0.1 s, else 0.5 s,
  `movement/walk.rs` `go_round`) or drops the walked level for a replan; spawn takes the
  first free point on the square at building + unit radius + gap
  (`production/spawn/closest_spot.rs`). Radii are the master's dat radii (`+0x5d8/+0x5dc`).
- **`SFTtech/openage` (GPL-3.0, docs for facts).** No unit↔unit mechanism (`path.h:17-26`
  request has no occupancy; `position.cpp:53-55` writes only the own curve). Its
  `doc/reverse_engineering/game_mechanics/pathfinding.md` states the game's 3 pathfinders
  + 2 obstruction systems (after Pottinger GDC-2000, Shelly 1999).
- **Published.** Klinger deck: shrink-to-point/expand-obstructions, "radius expansion
  approach" (pp. 23/65/83 — one line, see crosscheck review §2). Pottinger Jan-1999
  gamedeveloper pair: movement≠pathfinding, two-unit collision-resolution rules,
  "decide how much collision overlap is acceptable"; kindatechnical configuration-space:
  grow-by-radius + plan-for-centre "is the whole method for a round robot", w > 2c gap
  rule (theory, no game weight). Geldreich 2018 (ex-Ensemble): DE ported AoE2's
  obstruction manager — circular unit obstructions, square building obstructions.
  Dyson Godot tutorial: tertiary retelling of Klinger (one line).
