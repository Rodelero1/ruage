# Review — DE header branch + TEST.aoe2spgame stand count (U31 evidence)

## What changed
- `tools/savegame.py`: `Header.parse` accepts DE sentinel `version == -1.0` (`DE_VERSION_SENTINEL`); HD 0.0–12.5 gate unchanged for everything else.
- `tools/test_savegame.py`: new `test_a_de_save_with_minus_one_version_is_a_save_not_a_refusal` (synthetic `VER 9.4 + -1.0 + 4515430` fixture).
- `docs/archive/research/save-format.md`: DE header row appended (TEST measurement, 2026-12-01).
- No engine change: arrival seat, growth, ignore, routing untouched.

## RED → GREEN
- RED: new test failed with `NotASave: save version -1.0 is outside the range` — the HD-only gate refused the DE file.
- GREEN: sentinel branch added; 28 tests ok (8 skipped, pack-absent HD fixtures), TEST parses as `VER 9.4, -1.0`.

## Measurement (TEST.aoe2spgame, mine at 57.5,65.5)
- Container: 934,075 → 6,483,757 bytes inflated.
- 47 exact copies of (57.5, 65.5) = shared order target, excluded from stands (centre radius 0.000).
- `collect` window (52,60,63,71) `near=0.20`: 100 points, stride 68 x50.
- Touching band 0.60–0.98: **12 stands, mean 0.798, closest 0.332, mean-nearest 0.386** — already exceeds the 8-seat clamp spread.
- Wide band 0.60–2.50: 64 points incl. 19 grid artefacts (1.000 x4, 1.414 x3, 2.000 x4, 2.236 x8); **~45 real distinct stands** at 0.70–2.29 with no pile (closest 0.248).
- Reads for U31: ~45 spread seats vs 8-spread-plus-pile → points at porting the fuller search (50 tries), not keeping the clamp. Terrain half folds in regardless: water/edge never seats, so walkability test belongs in seat candidates either way.

## Performance
- Inflate+parse TEST: **20–26 ms** (3 runs: 26.1 ms, 23.9 ms, 19.6 ms), body 6.48 MB.
- Full `collect` scan (every-offset float pairs over 6.48 MB): **2067 ms**, 100 points. Tooling-only cost, not engine runtime; no engine A/B re-run in this slice.

## Stability
- Attacked: non-finite version still refused; `0xFF`-filled header still refused (`test_a_world_of_empires_file_is_not_an_age_of_empires_save`); HD 12.5/12.36 fixtures still parse (skipped pack-absent here, green where present); `.dat` VER 5.7 still refused as non-save.
- Deliberately NOT changed: `VERSION_MIN/MAX`, `iter_strings`, `find_game_clock`, engine arrival/growth/ignore/routing; U31 port itself is a separate ruled slice.
- Analysis read-only on game files; scratch in `/tmp`, nothing copied into repo (D8/D22); TEST file never staged (gitignored `*.aoe2spgame`).

## Evidence
- `/app/TEST.aoe2spgame` (owner 50-villager mine scenario, DE layout, `chmod 644` fixed 2026-12-01).
- HD contrast: `brit1` VER 9.4/12.5/1006.0, `1` VER 9.4/12.36/1000.0 vs TEST VER 9.4/-1.0/6.3e-39 (word-12 = 4515430 u32).
