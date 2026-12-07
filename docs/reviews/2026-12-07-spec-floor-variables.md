# Review — specs flipped to the variable floor, 0023 stale number corrected

## What changed (tests + signed-record correction, no production lines)
- `crates/sim/tests/overlap.rs`: both crowd specs now assert the owner's 2026-12-07 rule — every pair keeps its own radii sum (variables via `reach_between`, never a constant). Same-tick test flipped green→red with a dated correction note (its 0.172 was stale); staggered spec floor 0.100 → per-pair reach. Both red until the fix.
- `docs/adr/0023-de-routing-solver-sees-bodies.md`: stale 0.172 corrected in place (both scenes 0.000, all Idle pairs under contact), correction recorded, no rule change, Status untouched (still signed with the amendment).
- `docs/next-step.md`: compact updated before any edit.

## Performance
- Measured: `overlap` bin 37.27 s — 2 passed, 2 failed, both failures at exactly **-8000 raw** (-0.4 tiles: coincident centres against an 8000-raw reach), same-tick and staggered alike. Deterministic across runs.
- Measured: clippy 0 errors, `cargo fmt --check` clean.
- No acceptance-suite run: zero production lines changed, so no hash can move.

## Stability
- Attacked: the flip caught its own syntax error first (extra brace, fixed before the run) — the reds above are measured behavior, not harness breakage. `closest_pair` still feeds the deepest-passing tracker, so no helper went dead; clippy confirms no unused fallout.
- What this does NOT do (named): change any rule, touch production, or close anything — suite is now 3-red (replan pre-existing + 2 specs), all three specs with measurements, every previously-green test still green. The head-on rester pin and corridor tests are untouched by the floor change (corridor exception kept per owner verdict).
