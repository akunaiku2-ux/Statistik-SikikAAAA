# CORE-0014: Bounded fixed-offset `lag` in numeric `compute`

- **Status:** accepted bounded C2 extension; exact-target run [`50209909064`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50209909064) passed at source SHA `19eb454852880493d818ad792bf417abd91e8215`. After rebasing onto current `origin/main`, run [`50210593013`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50210593013) revalidated target SHA `0aea1996b8555f1de65c3ad1098d7ef2f851dcf3`; `core-integration`, `core-contract` (including independent bounded-compute checks), and `core-oracle-ols` passed.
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

The direct FFI regression checks default and explicit one-row behavior, offset two over nested expressions, source missingness, and raw order while filter and Split Group are active. Boundary tests accept the maximum offset and reject zero, signed, fractional, and over-limit values plus extra arguments; failed requests preserve both dataset metadata and rows. The shared operation fixture pins a two-row lag at revision 20 and rejects invalid offsets. Exact-target run [`50209909064`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50209909064) tested code SHA `19eb454852880493d818ad792bf417abd91e8215`; `core-integration` (rustfmt, Clippy, workspace tests), `core-contract`, and `core-oracle-ols` all passed. After the latest-main rebase, exact-target run [`50210593013`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50210593013) tested candidate SHA `0aea1996b8555f1de65c3ad1098d7ef2f851dcf3` and passed the same three CORE gates; `core-contract` also ran the newly added independent bounded-compute expression/history check. APP jobs and the optional polynomial diagnostic were skipped. Local Cargo/Rust tools are unavailable; pinned Tree-sitter parsing, fixture JSON parsing/sequential revision checks, and `git diff --check` passed as supplementary static checks. This is host-only evidence, not JNI/device validation, and does not complete C1/C2.
