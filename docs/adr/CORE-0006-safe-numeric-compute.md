# CORE-0006: Safe numeric `compute` expressions

- **Status:** the base safe-`compute` grammar passed exact-target host run [`50024244117`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50024244117) on CORE SHA `b6c9373a8fd02fdb6bb86269f61e857448aec661`; the one-row `lag(expr)` extension is implemented with fixture-backed tests. PR Rust run [`50120601642`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50120601642) reported rustfmt layout diffs in the new tests, now corrected; because that run failed, it is not compile/workspace pass evidence for this increment.
- **Date:** 2026-12-16 UTC.
- **Scope:** the `dataset_apply` operation `compute` only. This is one narrow C2 increment, not completion of C1/C2 or the full expression, transformation, or data-I/O surface.
- **Related contract:** `docs/requests/from-core/20261216-to-app-dataset-operation-contract.md`; fixture `rust-core/stat-ffi/tests/fixtures/dataset-operation-fix-contract.json`.

## Decision

Add a new computed column rather than allowing in-place overwrite. The operation has the strict JSON form:

```json
{"op":"compute","new_column":"log_income","expression":"ln(income)"}
```

`new_column` must be non-empty and unique within the dataset. The output storage type is `f64`, its measurement is `Scale`, and no source labels, measure, or user-missing codes are copied. It is evaluated against the current dataset while the session mutation lock is held; the resulting `Column` is then appended as one `DatasetHistory` operation. Apply/undo/redo use monotonic revisions; undo removes exactly the appended column and redo restores it. Invalid requests and allocation/type/name/history errors do not partially append a column.

## Expression language and semantics

The deliberately small parser accepts finite decimal or scientific numeric literals, `f64`/`i64` column references, backtick-quoted column names (a doubled backtick escapes a backtick), parentheses, unary `+`/`-`, binary `+`, `-`, `*`, `/`, and one-argument `lag`, `abs`, `exp`, `ln`, `log10`, and `sqrt` functions. Function names are case-insensitive. `lag(expr)` evaluates its argument on the immediately preceding stored row; the first stored row yields system missing. It uses raw dataset order and does not compact cases selected by a filter or apply Split Group/Weight Cases. Nested expressions such as `lag(x + 1)` are evaluated at the previous row; system/user-missing inputs propagate as system missing. Arithmetic precedence is conventional; operators at each level are left-associative. Expressions are parsed as data, never evaluated as Rust, a shell, or a script language. Unknown identifiers/functions, non-numeric columns, malformed syntax, extra fields, or output-name collisions reject the whole request.

System missing and user-missing inputs propagate as system missing. A zero divisor, `ln(x)`/`log10(x)` for `x <= 0`, `sqrt(x)` for `x < 0`, overflow, or any other non-finite intermediate/final value yields a system-missing output cell (`null` at the facade). The returned column has no user-missing flags. `i64` input values are converted to `f64` only when each non-user-missing integer is within ±9,007,199,254,740,992, the exactly representable integer range; otherwise parsing fails with `E_TYPE_MISMATCH` instead of silently rounding the input. The output is always `f64`.

To bound parser recursion and per-row evaluation, expressions are limited to 4,096 UTF-8 bytes, 64 nested levels, and 256 syntax nodes. The unsupported expression features include power, comparisons/conditions, assignments, multi-argument functions, `diff`, `zscore`, `dummy`, and all other unlisted functions. `lag` is limited to a one-stored-row shift; this does not implement offsets, time/index-aware alignment, or grouping-aware lags. These limitations are explicit; the operation is not an interpreter or a replacement for the planned broader C2 transform engine.

## Alternatives considered

- **Execute an existing language/parser:** rejected; `stat-lang` is a separate read-only analysis-script subset and arbitrary source evaluation would expand the security and compatibility boundary.
- **Overwrite an existing column:** rejected for this first unit because it complicates metadata ownership and reversible history. Users can create a distinct result and use the existing rename/drop operations.
- **Treat domain errors as whole-request failures:** rejected for row-level arithmetic. A missing result for the affected row preserves the remaining valid row results and matches the dataset's existing explicit missing-value model; malformed syntax and type errors still fail atomically before mutation.
- **Implement every transform function in one step:** rejected in favor of small, testable subsets. The one-row raw-order `lag(expr)` is a narrow C2 increment; `diff`, `zscore`, `dummy`, and broader/vectorized compute functions remain follow-up work. Weight Cases is a separate bounded operation specified and implemented under CORE-0012; this does not imply completion of C1/C2. Typed case filtering, append-only recode, dummy-column generation, and Split Group are separate bounded operations specified in `docs/adr/CORE-0008-typed-case-filter.md`, `docs/adr/CORE-0007-typed-recode.md`, `docs/adr/CORE-0009-typed-dummy-columns.md`, and `docs/adr/CORE-0010-split-group.md`; none expands `compute` beyond its explicitly listed functions or implies the broader transform language.

## Validation

Latest exact-target host run [`50024244117`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50024244117) on CORE code SHA `b6c9373a8fd02fdb6bb86269f61e857448aec661` passed `core-integration` (rustfmt, Clippy, and the full workspace test suite), `core-contract`, and `core-oracle-ols`, re-running the compute regressions alongside typed recode. Compute tests cover precedence, arithmetic/functions, escaped quoted names, exact `i64` input limits, system/user-missing propagation, domain/overflow-to-missing behavior, strict and rejected syntax, resource limits, no partial mutation, and add/undo/redo. The compute increment was first validated at exact target run `50002132004`; earlier attempts exposed a duplicate helper name, an incorrect fixture row expectation/window comparison, and formatting differences, all corrected before the passing compute run. APP jobs were skipped for target `core`. This remains host-only evidence and does not establish Android, JNI, device, native-ABI, license, Cargo metadata, or Cargo-deny validation.
