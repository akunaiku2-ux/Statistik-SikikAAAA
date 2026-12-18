# CORE-0012: bounded frequency Weight Cases

- **Status:** accepted for the first Weight Cases increment
- **Date:** 2026-12-16
- **Scope:** `stat-data`, `stat-engine`, `stat-ffi`, and CORE-owned contract/progress documentation only

## Context

Charter A.7.1 lists `weight` in `dataset_apply`, A.7.3 exposes the optional zero-based `DatasetInfo.weight_col`, and the CORE master prompt B.4 lists Weight Cases as a C2 data operation. The existing APP handoff requested a typed request contract, atomic/reversible behavior, and truthful analysis semantics. Those sources do not define the request grammar, weight type, interpretation, or which analyses consume weights. Split Group and Filter establish the relevant sibling patterns: strict JSON, session-owned reversible state, raw cases retained, and analysis snapshots that preserve the selection configuration.

## Decision

### Request and validation

The only accepted set/clear forms are:

```json
{"op":"weight","column":"frequency"}
{"op":"weight","column":null}
```

The object accepts exactly `op` and `column`; `column` is required. A string must be nonblank and name an existing numeric `f64` or `i64` column. `null` clears the active weight. Unknown fields, omitted/wrong-typed values, unknown names, and unsupported column types reject atomically. No aliases, coercions, or transformations are performed.

Weights have **frequency (case-count) semantics**, not analytic, probability, survey, inverse-probability, or precision semantics:

- Every observed weight must be a finite nonnegative integer. `f64` storage is accepted only for integral values; `i64` must be nonnegative. Fractions and negative values are rejected.
- System-missing and user-missing weight values mean “weight unavailable” and exclude that raw case from analysis. Zero is valid and excludes the case without marking it missing. Positive integer `w` represents `w` identical case replications, without physically expanding the dataset.
- The sum of observed weights in a dataset is capped at `2^53` (`9,007,199,254,740,992`), the largest total kept exactly representable in binary64. This bounds effective sample counts, degrees of freedom, and integer table cells. Selecting a weight column validates the entire column before committing.
- Weight edits and changes to user-missing metadata on the active weight column must preserve these invariants or fail without mutation. Renaming preserves the setting; sorting permutes weights with cases. Dropping the active weight column clears the setting, dropping a preceding column adjusts the index, and undo/redo restores the prior selection. Filter and Split Group do not alter raw cases and intersect with weighting only in analysis snapshots.

`DatasetInfo.weight_col` is the zero-based active column index or `null`. Weight configuration is session-only: it changes neither stored values, row count/order, row windows, nor CSV/TSV exports. It is not serialized by the currently implemented codecs. Apply/undo/redo use one ordinary history action with monotonic revisions.

### Weighted analysis supported in this increment

The currently implemented `general.descriptives.summary`, `general.descriptives.explore`, and `general.reg.ols` paths consume active frequency weights. Explore uses the effective replicated-case count for its histogram, and cumulative-frequency order statistics for its bounded Q-Q points without expanding rows. `run_script` delegates its supported summary/OLS commands through those same analysis paths, so it inherits the same semantics only for those supported commands. The active filter is applied before weighting; Split Group then partitions selected raw cases and each group receives its corresponding weights. With no active weight, existing unweighted results and code paths remain unchanged.

For summary, a row contributes only if the analysis variable is observed and the weight is observed and positive. `N` is the sum of the contributing frequencies. Mean is frequency-weighted; sample variance uses denominator `N-1`, and standard error of the mean is `SD/sqrt(N)`, matching explicit integer case replication. Quartiles use Hyndman-Fan type 7 on the conceptual replicated order statistics; the implementation must compute them from sorted values and cumulative integer frequencies rather than materialize repetitions. `Missing` counts selected raw rows with a missing analysis value or missing weight, once per row; zero-weight cases are excluded but are not counted as missing. An analysis with no positive-weight observed values follows the ordinary empty-sample error path.

For OLS, complete-case rows with positive observed weights enter frequency-weighted least squares. Coefficients, SSE, TSS, R-squared, residual degrees of freedom, residual standard error, and classical homoskedastic coefficient standard errors must match explicit row replication (within numeric tolerances). Effective `N` is the sum of frequencies, and residual degrees of freedom are `N - number_of_parameters`. Zero weights do not count as missing; rows missing the response, any predictor, or the weight are dropped listwise. Missing-value warnings count excluded raw rows; zero-weight exclusions are not treated as missing.

No other procedure may silently ignore an active weight. Methods without tested frequency-weight behavior must return `E_METHOD_NOT_IMPLEMENTED` while weights are active. `datasetRows`, `datasetColumnProfile`, raw metadata, and currently supported file exports remain raw-case views, not weighted inferential output.

## Alternatives considered

- **Analytic/survey weights:** rejected for this increment because variance, degrees-of-freedom, and design-effect conventions differ and require additional metadata. Calling all numeric weights equivalent would be misleading.
- **Fractional “frequency” weights:** rejected because exact case replication and integer effective degrees of freedom would no longer be defined. A future analytic/probability-weight design must be separately named and specified.
- **Physical case expansion:** rejected because a single frequency can be large and expansion would create avoidable memory and denial-of-service risks. Weighted QR and cumulative-frequency quantiles preserve the intended mathematics without expanding rows.
- **Silently ignoring weights in unsupported methods:** rejected because it produces plausible but false results. The engine fails explicitly until a method has an implemented and tested weighted path.

## Exact-target validation evidence

The current branch was rebased onto `origin/main` at `33c13d750d499e422c7369c883b71dbd8dd696e2`. Exact-target CORE workflow run [50086703474](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50086703474), dispatched with immutable target SHA `bf4c6295d1da50777b399d42885bddb68a235341`, passed `core-integration` (rustfmt, Clippy, and workspace tests), `core-contract`, and `core-oracle-ols`. The workspace suite includes strict Weight Cases FFI, multi-column history undo/redo, and weighted summary/OLS/script replication tests. The independent `dataset-weight-smoke` host contract also passed against an explicitly replicated fixture: it checks raw-row nonmutation, fractional-weight rejection and history, weighted Type 7 summary/missingness, and OLS estimates/standard errors. The OLS-oracle job's optional polynomial NIST diagnostic passed too.

Earlier exact-target run [50083017079](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50083017079) on SHA `80edb80cb8fcb00b9eea72a0924252a5b1ae2b04` passed the same three CORE gates before the rebase. The latest dispatch was CORE-only and skipped APP jobs; neither run establishes Android/JNI/device or distribution-license acceptance. C1/C2 remain incomplete.

## Validation obligations

Tests must cover strict FFI grammar and atomic errors; integer/type/range and missing-value validation; info, history, undo/redo, drop/rename/sort/filter/split interaction; no raw row expansion; summary results against explicit replication (including type-7 quantiles and missing/zero weights); and OLS estimates, fit statistics, and standard errors against explicit replicated cases through both the numeric API and `run_method`. Unsupported methods must not emit unweighted results when a weight is active. No full C1/C2 completion, JNI/device validation, survey-weight support, or weight persistence is implied.
