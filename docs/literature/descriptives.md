# Descriptives — numerical conventions and literature

**Status:** implemented increment on 2026-12-18 UTC; local Rust toolchain unavailable, exact-head GitHub validation pending. References below are not DOI-verified in this environment; the result/catalog therefore marks the journal citation `verified: false` and supplies neither DOI nor guessed URL.

## Scope

This note covers the implemented `general.descriptives.summary` engine path. It does **not** claim `general.descriptives.explore` (distribution charts/diagnostics) is implemented; that distinct registry ID remains planned.

The summary returns observed N, raw excluded/missing count, arithmetic mean, sample SD, SE(mean), minimum, Q1, median, Q3, maximum, IQR, adjusted sample skewness, bias-corrected sample excess kurtosis, null-theory SEs for the shape statistics, and a two-sided 95% Student-t confidence interval for the population mean. Missing system/user values are excluded. A present NaN/infinity is an error. For integer frequency weights, positive integer weights act as replicated observations without expanding the dataset; zero weights contribute nothing and are not counted as missing.

## Formulas and conventions

Let `m_r = (1/n) sum_i (x_i - xbar)^r`, `g1 = m3 / m2^(3/2)` and `g2 = m4 / m2^2 - 3`.

- Sample variance is `s^2 = sum_i (x_i-xbar)^2/(n-1)` and `SE(xbar)=s/sqrt(n)`.
- Reported skewness is adjusted Fisher–Pearson `G1 = sqrt(n(n-1))/(n-2) * g1`, for `n >= 3` and nonzero variance.
- Reported kurtosis is **excess** kurtosis, corrected as `G2 = (n-1)/((n-2)(n-3))*((n+1)*g2 + 6)`, for `n >= 4` and nonzero variance; a Gaussian reference has value zero.
- Null-theory standard errors use `SE(G1)=sqrt(6n(n-1)/((n-2)(n+1)(n+3)))` for `n >= 3`, and `SE(G2)=sqrt(24n(n-1)^2/((n-3)(n-2)(n+3)(n+5)))` for `n >= 4`. These are normal-null approximations, not robust/sample-specific uncertainty estimates.
- The mean interval is `xbar +/- t_(0.975,n-1) * s/sqrt(n)` for `n >= 2`. Student-t quantiles are computed by in-crate regularized incomplete-beta evaluation and monotone bisection; no normal approximation is substituted. Zero observed variance returns the degenerate interval `[xbar,xbar]`. For `n=1`, interval bounds are null.
- Hyndman–Fan type 7 quantiles remain used for quartiles. N below the required shape-moment degrees of freedom or a constant sample returns null for the corresponding shape statistic; it does not invent zero skew/kurtosis.

An online parallel central-moment merge (orders 2–4) processes repeated integer frequency counts without allocating one element per replicate. Any non-finite intermediate is rejected. Cancellation is checked in the data scan/sort path, as in the previous summary implementation.

## Literature

1. Joanes, D. N., & Gill, C. A. (1998). Comparing measures of sample skewness and kurtosis. *Journal of the Royal Statistical Society: Series D (The Statistician)*, 47(1), 183–189. **DOI/URL: not recorded; unverified here.** Supports distinguishing sample shape estimators and their bias corrections; it is not a verification of this implementation's test suite.
2. Hyndman, R. J., & Fan, Y. (1996). Sample quantiles in statistical packages. *The American Statistician*, 50(4), 361–365. **DOI/URL: not recorded; unverified here.** Documents quantile definitions; type 7 is the existing neutral-profile convention.
3. Student's t interval is the classical one-sample t procedure. A bibliographic source/DOI was not independently verified in this environment; no fabricated citation is emitted.

## Verification required before claiming complete

- Known-answer central-moment cases, small-sample undefined behavior, constant samples, frequency-weight equivalence, and Student-t critical values are unit-tested in `stat-engine`.
- Engine dispatch asserts the added contract table columns and the unverified literature reference flag.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` must pass on the exact pushed commit. These commands are not available in the local workspace and are **not yet claimed as passed**.
- `general.descriptives.explore`, plots, and all other methods remain separately planned until dispatched and validated.
