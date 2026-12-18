# CORE-0011: Stable basis for raw-power polynomial OLS

- **Status:** implemented and merged in PR #58 at `5afb826bb5dcec9327c2249fc33ccca3375731c2`; Issue #59 was closed after exact-main run [`50200162974`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50200162974) passed the independent Filip/Wampler1 polynomial diagnostic and all three CORE gates.
- **Date:** 2026-12-16 (UTC).
- **Scope:** improve neutral-profile OLS only when the input design is an intercept plus consecutive raw powers `x, x², …, xᵈ`. The public coefficients and standard errors remain in the caller's raw-power order.
- **Related issue:** [#59](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/issues/59).

## Context

The host diagnostic for NIST StRD Filip and Wampler1 constructs raw powers and compares the OLS coefficient estimates and classical standard errors against NIST-certified values with the existing bound `1e-10 * max(1, abs(certified))`. The comparison failed on multiple CORE SHAs while ordinary Longley/Norris/NoInt1 and multivariate oracle checks passed. The design was column-norm scaled before Householder QR, but a Vandermonde matrix can remain poorly conditioned after independent column scaling. The issue explicitly rules out relaxing the comparison tolerance.

## Decision

1. Detect the narrow, value-verifiable case: an intercept is requested, at least two predictors are present, and every predictor column agrees (within a small floating-point rounding allowance) with the corresponding consecutive power of the first predictor. Predictor names are not used as evidence.
2. Fit that model using `t = (x - center) / scale`, where `center` is the observed range midpoint. The scale keeps transformed powers in a finite range while avoiding needless rescaling for ordinary low-degree designs. All other design matrices, including every no-intercept model, continue through the existing OLS path.
3. Solve the centered/scaled design with the existing Householder QR. Apply two residual-correction steps in that basis using FMA-backed Neumaier accumulation for product and summation residuals; compute fitted values and residuals there as well with the same compensated products, avoiding unstable raw-power reconstruction for the diagnostics.
4. Map coefficients back by the triangular polynomial-basis transform. Map classical covariance factors by applying that same transform to `R⁻¹` and taking row norms, so the reported standard errors include all covariance terms (not just rescaled diagonal entries).
5. Keep the CORE-owned Wampler1 and Filip known-answer fixtures and compare every estimate and standard error with the unchanged NIST bound, including Wampler1's zero certified standard errors. Exercise both `fit_ols` and the `run_method` OLS result path.

The implementation is a targeted reparameterization, not a new public method or a change to the FFI contract. It does not alter `contracts/**`, the PLATFORM probe, APP code, or any NIST tolerance.

## Alternatives considered

- **Relax the NIST bound:** rejected; it would conceal the defect and contradict the acceptance condition.
- **Only divide raw monomial columns by their norms, or center/scale each feature independently:** rejected because those diagonal/featurewise adjustments do not turn the high-order Vandermonde columns into a well-conditioned polynomial basis. Exploratory calculations were diagnostic only; the acceptance evidence must come from the Rust tests.
- **Form normal equations:** rejected because squaring the design condition number makes this case less stable.
- **Always center every predictor or polynomial column:** rejected because arbitrary multivariate designs do not imply the same feature span after such a transformation. The no-intercept model is intentionally not centered.
- **Infer polynomial structure from column names:** rejected because names are not reliable numerical metadata. The optimization requires the actual columns to verify as consecutive powers.

## Regression coverage and validation

`rust-core/stat-engine/tests/nist_polynomial_regression.rs` embeds CORE-owned copies of the two NIST datasets (provenance and normalized hashes are in `rust-core/stat-engine/tests/data/README.md`). The test compares all certified estimates and standard errors for Filip and Wampler1 through both the typed fit and method-dispatch result. `stat-linalg` adds coverage for transformed standard-error factors and cancellation. The unchanged comparison bound is pinned in the test as `1e-10 * max(1, abs(certified))`.

Local `cargo`, `rustc`, and `rustfmt` are not installed, so Rust validation is hosted. PR Rust check [`50058951926`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50058951926) passed formatting, Clippy, workspace tests, and the linalg NIST comparison on candidate SHA `a736ec2389fd7b032f6d6d58779e0e6d6c7e80b7`. Exact-target workflow-dispatch run [`50059061152`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50059061152), invoked with that full `commit_sha`, passed `core-integration`, `core-contract`, and `core-oracle-ols`; the latter included the requested polynomial NIST diagnostic, which passed. The earlier `c3335ec301ebe2d353dd876401f3f9606e99669b` candidate failed Wampler1 B0 by `2.18278728425502777e-10` against the unchanged `1e-10` bound; FMA-backed Neumaier compensation corrected it without relaxing the tolerance. PR #58 merged at `5afb826bb5dcec9327c2249fc33ccca3375731c2`; exact-main run [`50200162974`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50200162974) targeted that immutable commit with `nist_polynomial=true` and passed `core-integration`, `core-contract`, and `core-oracle-ols`. Issue #59 is closed after that evidence. This establishes the reported NIST cases on the host, not general ill-conditioned OLS accuracy or JNI/device behavior.
