# OPEN — ADR 0018 amendment: self-contained rewrite (no meaning change)

**Where this stands:** ADRs 0001–0022 signed; `main` and `adr-migration` at `8dcf6cf`, pushed. Working repo `/app/ruage` on `adr-migration` (the `62611f` worktree pointer is broken after the reboot — work directly in `/app/ruage`). `docs/next-step.md` unstaged changes from the 0022 sign-off remain; this compact replaces them.

**Prior implementation (the thing this amendment describes, not changes):**
- Friends block regardless of alliance; the only collision answers are a bounded pause (higher handle pauses 0.25–1.50 s, keeps its path; lower proceeds) plus a repath. Lives in `crates/sim/src/world/motion.rs:10,753`, durations in `crates/sim/src/lib.rs:66`, lower-keeps-spot in `crates/sim/src/lib.rs:3311`. No depenetration is ever written back into a position.
- No per-man seats anywhere: the gather arm hands out no places; a man walks to his node and takes when his box is against it. Refused-long-enough (`STALLED_TICKS = 40`, `crates/sim/src/world/step.rs:922`, counting at `339,342,1611-1629`) and spent-node (`1558,1717`) re-tasks go to the nearest node of the same kind (`crates/sim/src/world/gather.rs:17,36,41,77`), never across kinds, never with a shove. `retask_workers` at `step.rs:349`.
- Conditional no-overlap as the adopted rule (binary-witnessed, not an engine struct): flag + margin, grow the tested box, test, reset both; terrain point-tested, never grown. Working margins 0.95 at the gather call / 1.0 on the walk — working values, not the game's constants.
- Pins holding it: `crowd_piles_up`, `gather_press_in`, `no_pushing` (2/2), `retarget` (1/1), `collision` / `collision_probe` / `contact_needs_one_collision`. Last full-suite baseline at 0022 sign-off: 942 passed / 2 failed (2 known pre-existing `modifiers` Town-Watch reds) / 23 ignored.

**Format rule (owner, 2026-11-28, first applied in 0022):** each ADR states every live rule in full sentences in its body — no D-id or ADR-number mentions in the content sections at all. Ids appear only in the title's own number, the Status line and the sign-off checklist (the rows the step deletes), and in MANIFEST, which is a non-normative index: a gloss that disagrees with its ADR is fixed at the gloss.

**To do, in order:**
1. Rewrite `docs/adr/0018-crowd-collision-retired.md` self-contained (this step): every live rule in full sentences, cross-ADR refs restated in one sentence, zero id mentions in content sections. Keep Signed status + amendment note. Fix MANIFEST header sentence (it still says "parenthetical aliases only" — contradicts the zero-in-bodies rule).
2. Verify: body-section grep for id patterns returns zero; pins green; full suite + fmt; review note with Performance + Stability; regen review INDEX.
3. Commit by name on `adr-migration`, merge to `main`, push. Leave `docs/next-step.md` for the owner to `/compact`.

No SPEC file in this tree (cited by section only); no changelog file (review notes + bank rows are the changelog).
