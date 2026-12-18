# CORE-0014: Bounded fixed-offset `lag` in numeric `compute`

- **Status:** accepted bounded C2 extension; hosted Rust/CORE validation pending.
- **Date:** 2026-12-16 UTC.
- **Scope:** `dataset_apply`'s safe numeric `compute` parser/evaluator only.
- **Related decisions:** [CORE-0006](CORE-0006-safe-numeric-compute.md), [CORE-0003](CORE-0003-dataset-mutation-history.md).

## Decision

Keep `lag(expr)` as the compatible shorthand for a one-row lag, and add `lag(expr, k)` for a fixed positive row offset. `k` must be a decimal integer literal in the inclusive range `1..=1,000,000`; expressions, signed values, fractional values, zero, and larger offsets are rejected before mutation. This bound is independent of dataset length: a valid offset larger than the row index yields a system-missing result for that row, and an offset larger than the whole dataset therefore yields an all-missing computed column.

For stored row index `r`, `lag(expr, k)` evaluates `expr` at raw stored row `r-k`. Rows with `r < k` are system-missing. A missing, user-missing, or undefined value at the source row propagates as system-missing. Existing computed-column type, metadata, history, revision, and atomicity behavior is unchanged.

Lag uses raw stored-row order. Filtering, Split Group, and Weight Cases neither compact, reorder, group, nor weight lag inputs; a separate sort operation can change the stored row order before `compute`. This remains a row-offset operation, not a calendar/time-index-aware or group-aware lag. Only the lag function gains an optional offset: `diff(expr)` remains the immediately preceding-row first difference, and the other functions keep their existing arity.

## Rationale and limits

A fixed literal offset is useful for common short-lag transforms while keeping evaluation predictable and constant-cost per output row. Requiring a literal avoids a second expression-evaluation mode, and a one-million-row ceiling makes the contract finite without tying valid syntax to a particular dataset size. The extension does not introduce sorting, time-series index metadata, group-specific behavior, dynamic offsets, or broader C2 transformation support.

## Regression evidence

The direct FFI regression checks default and explicit one-row behavior, offset two over nested expressions, source missingness, and raw order while filter and Split Group are active. Boundary tests accept the maximum offset and reject zero, signed, fractional, and over-limit values plus extra arguments; failed requests preserve both dataset metadata and rows. The shared operation fixture pins a two-row lag at revision 20 and rejects invalid offsets. The hosted Rust/CORE results will be recorded here after they complete; the source change is not yet claimed as compiled or tested.
