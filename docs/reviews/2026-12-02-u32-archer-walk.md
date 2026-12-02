# Measurement — U32 archer straight-walk fixture (scenario + save, Plan B)

## What was provided
- `/app/test.aoe2scenario` (828 bytes, 2026-12-02): the owner's flat-map archer scenario.
- `/app/TEST.aoe2spgame` (923 KB, 2026-12-02): save taken after the walk finished.
- Live debugger capture failed (anti-debug kills the session on attach/run even with
  ScyllaHide armed) — Plan B per 2026-12-02: static evidence, call args stay UNREAD.

## Extraction (read-only, nothing copied into the repo)
- Scenario parsed with `aoe2scenarioparser` 0.9.9 (GPL-3.0, used as a reader only,
  same rule as the genie reads: facts out, no code in). Scratch venv in `/tmp`, not committed.
- Save read with the tree's own `tools/savegame.py` (header: `VER 9.4`, DE `-1.0` sentinel)
  plus a scratch stride walk (not committed).

## Numbers
- Map 120×120, terrain id 0 everywhere (900-tile sample + full walk segment).
- 5 units, all player 1: 4× Outpost (const 598) at (67.5,40.5), (71.5,44.5),
  (75.5,48.5), (79.5,52.5); 1× Archer (const 4) placed at (63.5,40.5).
- Save's live table (877-byte stride, offsets `0x401bea` + k·877): the four towers at
  k=0..3 exactly, archer record next at k=4, standing at (80.625,56.917).
- Walk: (63.5,40.5) → (80.625,56.917) = 23.7 tiles, straight diagonal, all-grass,
  towers flanking ~3.8 tiles off-lane. The owner's straight-line requirement holds on
  the game's own data: no obstruction touched, no waypoint needed.

## Cross-checks
- All four save towers match the scenario towers exactly (position + stride) — the save
  is the same session as the scenario.
- Owner's screen counts convert to tiles as `x = col + 26.5, y = 93.5 − line`, verified on
  all four towers. That same conversion shows the owner's archer reading (41,57) was one
  diamond off: true placement is (63.5,40.5), screen (37,53). Session-specific, not general.
- Owner's "Small = 144" guess was wrong for this file: the scenario is 120×120.

## What this does and does not close
- Closes: a straight-walk fixture with game-true endpoints (start, end, lane, map) for the
  U32 port slice to test against — solver and port must both walk it straight.
- Does NOT close: the epilogue call args (`0x141077870` at the three sites), the
  entry/frontier structures — still UNREAD, still need a live session or stay filed.
