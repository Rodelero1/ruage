# Review — ADR 0034 amendment: formation speed (2026-12-16)

Docs-only amendment to the unsigned draft. Zero `crates/`/`config/`/`tools/` lines.

## What changed

- Owner amendment: a formation proceeds at the speed of its slowest unit. Formation movement
  is not implemented yet.
- `docs/adr/0034-constant-speed-collision-clock.md` Decision (Speed) rewritten: the November
  catch-up wording (behind faster, ahead never slower) is replaced by slowest-member formation
  speed as the only permitted variation, explicitly inert until formation movement lands.
  Evidence records the amendment date and the replacement.
- `docs/next-step.md` compact carries the amendment line.
- Verified the premise in code: "formation" in `crates/sim/src` occurs only as the moving-mates
  walk-over exemption (comments at `lib.rs:3670`, `world/step.rs:172-174`,
  `world/motion.rs:857,873`) — no formation movement, station-keeping, or formation speed exists.
  The draft therefore claims no implemented formation speed; individual constant speed remains
  the only live rule.
- The draft stays unsigned; this amendment asserts no verdict.

## Performance

- Zero engine diff; no probe owed (docs-only). `cargo fmt --check` not applicable to prose and
  the tree's Rust is untouched (`git diff HEAD -- crates/` empty, checked this slice).

## Stability

- Attacked: consistency of the amendment with the rest of the draft — the constant-speed bullet
  is untouched, the plumbing open item in Consequences still stands (slowest-member speed is a
  formation-level dat-speed division, not acceleration plumbing), and no other section referenced
  the removed catch-up wording (full-file read of the Speed and Evidence sections).
- Attacked provenance: bank rows remain restored and the manifest remains Draft — this amendment
  changes draft text only and cannot be misread as a signing by any tooling.
- Own errors this slice: none in the edits; the premise check (grep) preceded the text change.
