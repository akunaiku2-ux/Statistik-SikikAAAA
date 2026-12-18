# CORE-0017 — Deterministic descriptive exploration output

**Status:** Accepted for the bounded `general.descriptives.explore` implementation (2026-12-18 UTC).

## Context

The A.8 registry includes `general.descriptives.explore`, distinct from `general.descriptives.summary`. The existing result model only represented tables, while the v1 result contract also defines chart blocks. Merely relabeling or repeating summary output would not satisfy the method's exploratory purpose; conversely, inferential normality tests and undocumented chart conventions must not be implied by plots.

## Decision and contract

- The method is implemented for the `neutral` profile and requires 1–64 numeric variables in the `variables` role. It honors the same typed system/user-missing handling, active analysis snapshot, cancellation, and frequency-case weights as numeric summary. Positive integer frequencies represent replicated observations without row expansion; zero and missing weights follow CORE-0012. Split Group continues to be applied by the existing FFI group executor, which namespaces all emitted block IDs/context.
- Results contain a descriptive-statistics table followed, for each selected variable in request order, by one histogram chart and one normal Q-Q chart. The summary table's columns/conventions remain those of `general.descriptives.summary`; its block ID is `descriptives.explore.summary`.
- Histograms use equal-width bins over the observed minimum-to-maximum range. The requested bin count uses Freedman–Diaconis width `2*IQR/N^(1/3)` when the width is finite and positive, otherwise Sturges `ceil(log2(N))+1`; the result is clamped to 1–100 bins. Bins are left-closed/right-open except the final bin, which includes the maximum. A constant sample uses one bin. The y-axis is replicated-case frequency, including under frequency weights.
- The normal Q-Q chart uses deterministic plotting positions `(rank + 0.5)/N` and an inverse-standard-normal quantile approximation. At most 512 points are plotted; larger effective samples use evenly spaced rounded order-statistic ranks, including the endpoints. Weighted order statistics use cumulative frequencies. A reference line passes through the observed median and Q1/Q3, with slope `(Q3-Q1)/1.3489795003921634`. The line is a visual guide, not a test or confidence envelope.
- Both charts use the existing v1 chart block shape (`id`, `chart_kind`, title, axes, series with `name/kind/x/y/lo/hi`, and annotations). Histogram uses `generic`/`bars`; the Q-Q chart uses `qq`/`points` and `line`. The serializer emits finite JSON numbers only; numerical overflow is an explicit method error rather than silently malformed chart data. IDs include the request-order variable index and are stable for a fixed request.
- The output is descriptive. It does not calculate normality p-values, formal goodness-of-fit tests, density estimates, or inferential bands. Literature entries are retained with `verified:false` until citations are independently checked.

## Validation obligations

Engine tests cover the block/column schema, missing data, histogram bins/counts, finite Q-Q values, reference-line series, frequency-weight equivalence to explicitly replicated cases, catalog capability, and existing summary regressions. FFI tests cover serialized chart blocks through the method job. The standard hosted CORE integration gate must additionally establish rustfmt, Clippy with warnings denied, and workspace test success; contract and OLS oracle gates are required as project CI checks. No completion of CORE phases C1/C2 or the CORE Definition of Done is inferred from this method.

## Alternatives rejected

- Marking the method implemented while returning only summary: does not implement distribution diagnostics.
- Adding a normality test or p-value: a separate method with calibration and explicit inference conventions is required.
- Expanding frequency-weighted rows for plots: risks unbounded allocations and is unnecessary; cumulative-frequency order statistics preserve the case-replication semantics.
- Unbounded bins or Q-Q point arrays: output growth could be disproportionate to the intended visual diagnostic; the caps are deterministic and disclosed in annotations.

## Evidence

Hosted exact-target run and PR review evidence will be appended after the implementation target is checked. Local Rust/Cargo execution is not used as the verification path in this workspace.
