# W1 black-box fixture matrix (Win11 box, 2026-12-02)

Four scenarios authored from the proven U32 fixture (120×120 all-grass
v1.59, cloned via `aoe2scenarioparser` 0.9.9 as a reader+writer; roundtrip
verified: unit counts and map size re-parsed from the written files).
Files sit **untracked** at `/app/w1*.aoe2scenario` — never commit them.
Stone wall const 117 (`config/names.toml:127`); archer const 4.

| # | File | Setup | Order | Save as |
|---|---|---|---|---|
| W1a | `w1a-sealed-goal` | 1 archer (63.5,40.5); 8 stone walls ringing tile-center goal (90.5,60.5) | walk to (90.5,60.5), wait until Idle | `w1a-sealed.aoe2spgame` |
| W1b | `w1b-crowded-arrival` | 1 walker at (63.5,40.5); 5 holder archers arced east/north/south of the goal (82.3,56.9 / 81.8,58.3 / 80.6,58.6 / 79.4,58.3 / 82.0,55.6), southwest quadrant open | single-click ONLY the lone western walker, walk to (80.625,56.917), wait until Idle (holders are never ordered) | `w1b-crowded.aoe2spgame` |
| W1c | `w1c-fork-gaps` | 1 archer (63.5,40.5); wall column x=72.5, y=36.5–60.5, gaps at y=48.5 (1-wide, on-lane) and y=54.5–56.5 (3-wide) | walk to (80.625,56.917), wait until Idle | `w1c-fork.aoe2spgame` |
| W1d | `w1d-single-door` | 1 archer (63.5,40.5); wall column x=72.5, y=36.5–60.5, single gap at y=52.5 (off-lane) | walk to (80.625,56.917), wait until Idle | `w1d-door.aoe2spgame` |

Lane note: the straight lane (63.5,40.5)→(80.625,56.917) crosses x=72.5
at y≈48.7 — inside W1c's 1-wide gap by design, ~3.8 tiles above W1d's door.

## What each fixture discriminates (maps to S1 §5 ask 7)

- **W1a**: does the sealed goal fall back to a closest point (which site
  fires — post-loop site 1/3 — and where the unit stops), or refuse?
- **W1b**: single walker seating against 5 held bodies — which seat wins
  with the southwest open, and does all-held-adjacent jam or slide.
- **W1c**: 1-wide on-lane gap vs 3-wide off-lane — gap choice; threads
  the on-lane gap or detours. Box-growth evidence.
- **W1d**: forced detour through an off-lane door — repath shape and
  the loop's best-cost tracking under a wall.

## Formation confound (owner note 2026-12-02 — formations unimplemented)

No W1 fixture orders a group: DE moves multi-unit selections in line
formation (offset slots, formation keeping), which this engine does not
implement, so any group order would measure formation offsets instead of
the routing/arrival under test. W1b was redesigned for this: the crowd
is 5 pre-placed standing holders, and only the lone walker is ever
ordered — single-unit movement throughout. If a future fixture needs a
moving crowd, it belongs to the formation slice, not the port slice.

## Run recipe (same pipeline as the U32 archer walk)

1. Copy the four `.aoe2scenario` files to the Win11 scenarios folder.
2. Load each, give the order by clicking the named point, wait until
   the unit(s) go Idle (no mid-walk save needed).
3. Save, return the four `.aoe2spgame` files; parsing stays read-only
   on this side (save stride walk, same as U32).

## Out of scope (explicitly skipped)

Forced-dump tools and protector patching (injection tripwire); kernel
debuggers (HyperDbg/TitanHide) unless W1 + S1 leave a named gap;
ETW/W2 trace — available on request, not needed to start.
