# Review — ADR 0035 amendment: farm exception to invariant 4 (2026-12-16)

Docs-only amendment to the unsigned draft. Zero `crates/`/`config/`/`tools/` lines
(`git diff HEAD` on those paths verified empty).

## What changed

- Owner amendment: "A gathering villager doesn't move" gains a farm exception — a villager
  gathering food from a farm randomly walks within the farm plot.
- Evidence read before editing: the wiki farm page's trivia records farmers walking a square
  centred in the farm (before the centring change, a 2×2 square that avoided the tiles along
  one corner's edges). Paraphrased in the draft; no wiki text copied.
- `docs/adr/0035-...md`: Decision invariant 4 now carries the scoped exception (movement
  inside the plot while farm-gathering; leaving the plot, or moving while gathering anything
  else, still fails); Evidence's owner-rulings bullet records the amendment; Consequences
  names the engine status honestly.
- Engine status, verified this slice: no within-plot wander exists in the gather code
  (`crates/sim/src/world/gather.rs` read by grep — farm is a one-farmer workplace where the
  farmer stands and takes), and the invariant fixture (`a_villager_who_is_gathering_does_not_move`,
  `crates/sim/tests/invariants.rs:340`) asserts stillness for every gathering villager at his
  node. Wander and fixture exemption therefore land together in their own later slice; this
  amendment claims no shipped wandering farmer.
- `docs/next-step.md` compact carries the amendment line. Draft remains unsigned.

## Performance

- Zero engine diff; no probe owed (docs-only). `next_step.py --check` clean (10,777 bytes).

## Stability

- Attacked scope: the exception is bounded twice — farm food only, and inside the plot only —
  so it cannot be read as permission for a gathering villager to drift, reseat, or cross to
  another node mid-gather (that remains the refused-square path, not invariant 4).
- Attacked provenance: wiki fact checked against the fetched page before writing (centred
  square now; 2×2 corner-avoiding square before), owner amendment dated in Evidence.
- Own errors this slice: none in the edits; the first wiki fetch returned mostly navigation
  boilerplate, so the trivia passage was located by targeted search of the saved page before
  any claim was written.
