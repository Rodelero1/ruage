# OPEN — defect program: empty the divergence register (owner, 2026-11-30)

**Where this stands:** 0014 amended self-contained + trimmed (`86a1de5`, both branches, pushed). Owner redirected the program: drop the diverging rulings, record AI/mod support as the far-side goal, work the DEFECT table top to bottom. Register: 13 DEFECT rows (2 new: crowd separation, routing engine), 5 OURS rows left (2 revoked, rest read "the same" or are project shape).

**Prior implementation (defect row 1 — the plan's body test, not changes):**
- Ours blocks a tile only when its CENTRE is inside a stander's grown box; the game stamps every tile the box touches (rect clamped to indices). Register cites `FUN_007f9d80` → `FUN_007f9b70` → `FUN_007f6ff0`.
- Constraint: D349's third clause (`has_route && moved`) stays — dropping it replanned every crowd. The port must not re-break that.
- Crosscheck (HD binary reads, DE genie port, our test location + port sketch) running in background → `docs/archive/research/crosscheck-2026-11-30-plan-body-test.md`. Implement test-first only after it lands and the owner rules.

**Format rules in force:** ADR bodies zero D-id/ADR-number; retirement files keep live rules + divergence pointers only (owner 2026-11-30: cut the old way); register rows carry sources; U30 (AI + mod support) starts only when the register is empty.

**To do, in order:**
1. Read the crosscheck note when it lands; verify its tree cites.
2. Write the failing test first (centre-vs-touch tile case), watched failing.
3. Port the stamp rule test-first; full suite + review note with Performance + Stability.
4. Commit by name, branches level, push. Leave this file for the owner to `/compact`.

No SPEC file in this tree (cited by section only); no changelog file (review notes + register rows are the changelog).
