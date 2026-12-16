# Review note — crates/fixed slice A: InvalidDivisor diagnostic (2026-12-16)

- Base: c0127d4. Diff: `crates/fixed/src/lib.rs` only, +37/−13. No arithmetic changed.
- What: new `FixedError::InvalidDivisor { divisor }` + Display
  `"divisor {divisor} must be positive"`; 3 guards switched from `OutOfRange`
  (parse scale, checked_mul scale, div_exact divisor); existing test `:386`
  updated. `Scale` newtype refused per ADR 0007/0008.
- TDD: RED watched failing (`div_exact_zero_names_divisor`,
  `parse_zero_scale_names_divisor` vs old "overflows i64 at scale" render),
  GREEN minimal. Seam is public `to_string()`; expectations from ledger
  Outcome A (`docs/reviews/2026-12-16-fixed-loop.md`).
- Gates (verified twice — builder + reviewer independently, I re-verified):
  `cargo test --offline -p ruage-fixed` 13/13 pass;
  `cargo clippy --offline --all-targets -p ruage-fixed -- -D warnings` clean;
  `cargo fmt --check -p ruage-fixed` clean.
- OCR: `ocr_health` OK; full `ocr_review` on the file: 0 findings
  (2 internal searches timed out — reviewer passes, non-blocking).
- Verdict: LAND, no blocking findings. Nits deferred: parse doc `:87-90`
  doesn't name the variant; `checked_mul` guard lacks a direct test.

## Performance

- Suite: 13 tests in 0.00s (no timing delta possible — diagnostic-text only).
- Measured: error paths now do zero `format!` allocations (3 removed at the
  guards; the message is built once in `Display`). Hot paths (add/sub/mul/div)
  untouched — no probe A/B run, nothing to measure a delta on.

## Stability

- Attacked: downstream exhaustive matchers on `FixedError` — none exist
  outside `crates/fixed` (grep clean in data/sim); sim `div_exact` callers
  use `map_err` and pass positive tick rates (`max(1)` clamps), so the new
  variant is unreachable from validated paths; variant construction is total
  and `Display` cannot fail beyond formatter IO. Residual risk: external
  exhaustive matchers (none in-tree; conformance is a separate workspace)
  would need a new arm — accepted semver cost of a public enum fix.
