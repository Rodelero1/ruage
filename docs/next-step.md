# OPEN — next tranche: ADR 0017 amendment (self-contained rewrite)

**Where this stands:** ADRs 0001–0022 signed; 0018 amended self-contained 2026-11-29 (commit `c05f59f`) plus a same-day resources-crosscheck follow-up (tree-observed, code-general; pause numbers restored). Working repo `/app/ruage` on `main`/`adr-migration` (the `62611f` worktree pointer is broken after the reboot — work directly in `/app/ruage`).

**Prior implementation (what 0017's rules describe, not changes):**
- No per-man seats: gather arm hands out no places; take when box is against node; refusal counting (`STALLED_TICKS = 40`, `step.rs:922`) and spent-node re-tasks to nearest same-column node (`gather.rs:nearest_like/nearest_like_free`).
- Pins: `working_men_never_move`, `no_pushing` (2/2), `retarget`. Baseline 942/2/23 (reds 2 known pre-existing `modifiers` Town-Watch).

**Format rule (owner, 2026-11-28):** ADR bodies state every live rule in full sentences — zero D-id or ADR-number mentions in content sections. Ids only in the title's own number, Status line, sign-off checklist, and MANIFEST (non-normative; gloss disagreeing with its ADR is fixed at the gloss).

**To do, in order:**
1. Rewrite `docs/adr/0017-gather-standoff-retired.md` self-contained (worst remaining: 33 ref-lines). Keep Signed + amendment note, no re-verdict.
2. Verify: body-section id grep ZERO; pins green; review note with Performance + Stability; regen review INDEX.
3. Commit by name, branches level, push. Leave `docs/next-step.md` for the owner to `/compact`.

No SPEC file in this tree (cited by section only); no changelog file (review notes + bank rows are the changelog).
