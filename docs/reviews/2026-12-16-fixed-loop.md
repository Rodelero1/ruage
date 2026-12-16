# Review loop — crates/fixed pilot (adjudicate-only)

- HEAD: e1d7668d243edd7a9fb324865536466b4e6d9786
- Scope: crates/fixed (src/lib.rs 395 lines, Cargo.toml) at committed HEAD. `git diff --merge-base HEAD` empty; untracked files excluded (AoE2DE/, *.aoe2scenario, *.png, .opencode/ etc.).
- Mode: adjudicate-only, no code fixes in loop. Accepted Must-fixes become separate test-first slices later.
- Roles: Review = `review` agent (Muse Ember + OCR + rust skills, adversarial on performance/stability). Build scrutiny = `general` agent (DeepSeek + Rust skill), replies Accept-fix / Refute / Defer per finding.
- Stop rule: max 6 rounds, stop without agreement and escalate with open ledger. No 7th round, no force-land. Agreement judged by reviewer verdict, not orchestrator.
- OCR: green in Build session 2026-12-16 (provider:opencode-go, deepseek-v4.1-flash, tool-call round trip verified).

## Round log

### Round 1 — review landed (BLOCKING FINDINGS PRESENT)
- Review subagent: ses_d80ba7a52ffedFoF0znJ3W585p (review agent, opencode/muse-ember-1.1-free).
- Skills: `rust-code-review` loaded. OCR healthy (v1.14.9, deepseek-v4.1-flash); preview scope 203 untracked files, `crates/fixed` absent, no full run forced. Gates: `cargo test -p ruage-fixed` 11 passed, clippy `-D warnings` clean, fmt clean.
- Must — lib.rs:228-231: `div_int` panics via assert on caller-supplied 0/negative vs siblings returning errors; breaches crate standard :352-354. Fix: return Result like div_exact.
- Should — lib.rs:82-85,194-196,213-215: invalid scale/divisor mislabelled OutOfRange, Display misreads; ADR 0008 diagnosability. Fix: InvalidScale/InvalidDivisor or Scale newtype.
- Nit — lib.rs:127-159: unbounded digit accumulation false-refuses trailing-zero / 39-dp values as OutOfRange (enshrined :358-365). Safe-direction.
- Nit — lib.rs:237: div_round guard debug_assert only; negative denominator misrounds in release (unreachable today). Fix: assert! or nonzero type.
- Nit — lib.rs:9 vs :257: doc "never a literal" vs test const S=20_000. Reword to production code.
- Stability attacks: i64::MIN×MIN, 300-digit parse, div_exact MIN/-1, div_round halves — all safe; hot paths allocation-free.
- Build scrutiny dispatched (general + DeepSeek), verdict per finding: Accept-fix / Refute / Defer.
- Build subagent: ses_d80b8b5a4ffe8Yu8V2sHMS984I (general, opencode/deepseek-v4.1-flash-free). Scrutiny landed:
  1 div_int assert: REFUTE (precondition documented :227, zero non-test callers, :352-354 is input-text only; Result would force unwrap at const sites).
  2 mislabelled OutOfRange: ACCEPT-FIX narrowed (ADR justification refuted — loader validates at crates/data:293-298; but public enum puts divisor in `scale` field, Display misrenders). Seam: error enum + Display + 4 sites + tests :382-385.
  3 trailing-zero/39-dp: DEFER (real mislabel but unreachable — corpus ≤4dp; fix needs value-dependent arm table; owner: parse-taxonomy slice).
  4 div_round debug_assert: REFUTE (private fn, both callers guard; assert! adds per-tick branch).
  5 doc vs S const: ACCEPT-FIX doc-only, no test possible.
  Counts: Accept 2 / Refute 2 / Defer 1. Build sees no remaining blocking issue.

### Round 2 — reviewer re-verdict: NO BLOCKING FINDINGS
- 1 div_int: DROP Must → Nit. Zero non-test callers verified; :227 documents precondition, :229 carries value; :352-354 citation withdrawn (input-text only); :231 expect unreachable. Tripwire: revisit (Result/NonZero) if config-derived caller appears.
- 2 OutOfRange: DEFEND only as narrowed non-blocking Should. Loader crates/data:293-298 + sim max(1) callers drop ADR-0008 claim. Residual: div_exact:213-216 stores divisor in public `scale` field, Display :51 misrenders. Accepted Display/enum-label fix; Scale newtype refused.
- Nits/defer unchanged; corpus ≤4dp confirmed (crates/data/tests/corpus.rs:69-88).

## Outcome — AGREEMENT (round 2 of max 6)
- Reviewer: NO BLOCKING FINDINGS. Build: no remaining blocking issue. Adjudicate-only, no diff landed.
- Accepted follow-ups become separate test-first slices later (not in loop):
  A. Display/enum-label slice — seam: FixedError enum + Display + 4 construction sites + tests :382-385. Failing test: div_exact(0)/parse scale-0 to_string names divisor, never "scale"/"overflows".
  B. Doc-only reword :9 "never a literal" → "never in production code" (test const :257). Docs-only, owes note, not gated.
  C. Deferred parse-taxonomy table (trailing-zero/39-dp arm labelling) — owner: next parse slice; needs (int magnitude, first-significant-digit) table.
- Tripwire: div_int Result/NonZero if a non-test config-derived caller ever appears.

## Performance
- No allocation in add/sub/mul/div hot paths (reviewer reasoned + suite). One i128 division per mul/div_int — trivial at 4096 entities × 20 Hz. Parse O(n) load-time only. No probe A/B run: adjudicate-only, no code changed; numbers owed by each fix slice when it lands.

## Stability
- Attacked: i64::MIN×MIN mul (2^126 < i128::MAX → Overflow, plus half-denominator cannot overflow); 300-digit parse (checked accumulation → OutOfRange, no release wrap); div_exact MIN/-1 (excluded by >0 guard :212); div_round odd/even + negative halves (correct half-away-from-zero). Zero non-test div_int callers; loader + max(1) clamps make mislabelled arms unreachable. Residual risk is diagnostic text only (public enum field), no wrong arithmetic.
