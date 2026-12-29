# Review — drop-site ranking by Euclidean² wall gap (2026-12-29)

Build-review-loop slice settling the ranking-measure clause ADR 0039
carried as open, on the owner's approved option A ("A", 2026-12-29).
Round 1: builder RED→GREEN, reviewer AGREE with zero blocking findings
(one caveat carried below, not softened). Main session verified the diff
by eye and amended the signed ADR 0039 with a dated amendment (Status
records the move; the ranking clause leaves Consequences' Open list and
is restated as settled; original signed text otherwise kept).

**What landed:**

- `crates/sim/src/lib.rs`: the clamped per-axis gaps move verbatim into a
  private `wall_gaps` helper; `wall_gap` is `dx.max(dy)` over it
  (Chebyshev, semantics unchanged); new sibling `wall_gap_sq` returns
  `dx*dx + dy*dy` on the same box.
- `crates/sim/src/world/sites.rs`: `nearest_drop_site` ranks by
  `(wall_gap_sq, anchor², id)`; stale ranking comments corrected.
  Candidate filter unchanged. `step.rs`/banking untouched;
  `gap_to_footprint` deliberately not used (its box derives from
  `tile_of(position)`; the agreed shape keeps `wall_gap`'s geometry and
  changes only the metric).
- Witness `an_euclidean_nearer_wall_wins_a_chebyshev_tie_over_the_nearer_anchor`
  (`crates/sim/tests/gather.rs`): Chebyshev tie at 1 tile (asserted via
  the public, unchanged `footprint_gap`), TC straight (Euclidean² 1) vs
  camp diagonal (Euclidean² 2, anchor much nearer). Watched failing on
  unmodified code — `left: Some(EntityId(9103))` camp,
  `right: Some(EntityId(9102))` TC — and green after. The reviewer
  reproduced that RED independently in a HEAD worktree with only the
  test patch applied (generated `config/gamedata/` copied in so the
  fixture ran rather than skipped; disclosed there).

## Performance

- **Probe A/B, acceptance headless, seed 7, 48,000 ticks, same generated
  data** (reviewer-run; builds excluded, 1 warmup discarded, each binary
  deterministic across repeats, md5-verified):

  | | HEAD | Slice |
  | --- | --- | --- |
  | Timed runs | 30.804s, 30.065s | 52.283s, 61.269s |
  | Final stocks (2400.0s) | wood 1729, food 463, gold 646, stone 200 | wood 1390, food 613, gold 600, stone 200 |
  | Final line | entities=140, repaths=39861, plans=56385 | entities=145, repaths=70694, plans=88885 |

- **Caveat, plainly:** on this seed-7 trajectory the slice match runs
  materially slower (~1.6–2.0×) and ends with a different economy. The
  attribution is trajectory, not per-call cost: `nearest_drop_site` keeps
  identical algorithmic cost (same candidate scan and footprint lookup,
  two extra multiplies), trajectories are identical through 400s and
  diverge by 800s, and the counters explain the time (repaths +77%,
  plans +58% — more pathfinding in a different, still-completing match;
  both economies finish all 48,000 ticks with growing stocks). An
  interleaved extra HEAD run (30.065s) rules out box drift, but the exact
  ratio is noisy on this box and a single chaotic seed cannot separate
  "Euclidean choices route worse" from "any perturbation re-rolls the
  match". Recorded as measured; if seed-7 wall-clock is ever treated as
  a hard gate, that is an owner call over this note.
- Suite counts unchanged by the slice: `cargo test --offline -p ruage-sim`
  713 passed / 9 failed / 21 ignored on both builder and reviewer runs;
  gather suite 24/24. The 9 failures are proven pre-existing by name on
  HEAD (see Stability).

## Stability

- **Attacked the refactor equivalence:** reviewer compared against
  `git show HEAD:crates/sim/src/lib.rs` — the old `wall_gap` body moved
  verbatim into `wall_gaps`; `?` propagation, box arithmetic and clamps
  identical. Chebyshev consumers undisturbed: banking (`step.rs` not in
  the diff) and `building_under` (`lib.rs:4346`). Public `footprint_gap`
  stays Chebyshev and the new test labels it so.
- **Attacked overflow:** scale 20000 raw/tile, at a 480-tile map
  dx ≤ 9.6e6, dx²+dy² ≤ 1.8e14 ≪ i64::MAX; and wall_sq ≤ anchor² (the
  per-axis wall gap never exceeds the per-axis anchor distance), so the
  new multiplication adds no risk class beyond the existing anchor².
- **Attacked ties and edges:** `(wall_sq, anchor², id)` is a total
  order; `unwrap_or(i64::MAX)` parity preserved for footprint-less
  candidates. Carrier inside/on two footprints gives 0=0 → anchor² → id,
  identical to before. Beyond-tie disagreement is the intended change:
  A(4,0) vs B(3,3) — Chebyshev picked B (3<4), Euclidean picks A
  (16<18), matching the original's sqrt form.
- **Attacked the TDD trail:** RED reproduced on clean HEAD by the
  reviewer (above), not taken on the builder's word. The test drives
  `Gather` and polls `Task::Return` — a behavior seam, helpers
  unreachable from an integration test. Expected values come from spawn
  geometry, not from the code under test.
- **Attacked pre-existing reds:** all 9 named failures reproduced by
  name in the reviewer's HEAD worktree (click_spot 1, contact 1,
  foundation_model 3, modifiers 2, right_of_way 1, stances 1) and
  identically in the main tree. None is in gather/drop-site code; no
  new red.
- **Deviation named (mine):** the exact offsets in the dispatch spec
  (Chebyshev 2) failed for the wrong reason — the seeded Town Centre
  (EntityId 1) won. The builder shrank both gaps to 1 tile, preserving
  every invariant (tie, TC dy=0, camp diagonal, camp anchor nearer,
  Euclidean² 1<2). RED and GREEN both ran clean at the shrunk geometry;
  the seeded-building interference is a property of the seeded scene,
  same class as the neighbouring anchor fixture.
- **OCR adjudicated:** reviewer's `ocr_review` on the workspace diff —
  1 low finding on the untracked foreign `.herdr-restore.json`
  (pre-existing harness state, never staged; refused for this slice as
  in prior notes) and zero findings in `lib.rs`/`sites.rs`. OCR's
  default coverage excluded `gather.rs`; the test file was covered by
  the reviewer's manual audit instead. Nits accepted/refused: Euclidean²
  scene values are derived in comment from spawn offsets rather than
  numerically asserted — accepted, indirectly pinned by the tie +
  anchor + drop assertions under both measures. The stale ranking
  sentence in generated `docs/site/index.html:4110` — refused here:
  regenerating that page sweeps the 0036–0039 deletions in one diff and
  is a separate generated-docs sweep (earlier signings left it
  untouched on the same reasoning); code comments, test and ADR state
  the measure correctly.
- **Own errors:** the spec-offset mistake above (my scene arithmetic
  ignored the seeded TC, which the neighbouring fixture's offsets
  already avoid); caught at RED for the wrong reason, corrected before
  any production code existed. No other misreport: builder and reviewer
  suite counts agree exactly (713/9/21), and the probe slowdown is
  reported as measured rather than averaged away.
