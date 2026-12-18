# CORE-0008: Reversible typed case filter for analysis jobs

- **Status:** single-predicate filtering passed exact-target host validation for CORE SHA `3584dbc6f252f5bc7176b043ff96232bd46902ea` on run [`50034156901`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50034156901); additive bounded `filter_group` passed exact-target CORE gates at SHA `0c9f0a2e18e699a66dabb8b2332a2a8ced97870d` on run [`50220431116`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50220431116).
- **Date:** 2026-12-16 UTC.
- **Scope:** the bounded `dataset_apply` `filter` and `filter_group` operations, filter state in `stat-data::Dataset`, and selected-row snapshots used by `run_method` and `run_script`. This is a C2 transform increment, not full C1/C2 completion.
- **Related contract:** `docs/adr/CORE-0003-dataset-mutation-history.md`, `docs/requests/from-core/20261216-to-app-dataset-operation-contract.md`, and `rust-core/stat-ffi/tests/fixtures/dataset-operation-fix-contract.json`.

## Decision

Represent case selection as an optional Boolean mask aligned to the stored row order. A filter never deletes, renumbers, or reorders stored cases. `DatasetInfo.filter_active` reports whether a mask is active; `n_rows`, `dataset_rows`, and CSV/TSV save continue to describe/expose all stored cases. The selected-row analysis snapshot copies the selected cases and preserves column metadata without mutating the session dataset.

A comparison filter has this strict v1 JSON form:

```json
{"op":"filter","column":"score","comparison":"gt","value":2.5}
```

`column` must exist; `comparison` is exactly one of `eq`, `ne`, `lt`, `lte`, `gt`, `gte`, `is_missing`, or `is_not_missing`. For the first six comparisons, `value` is required and must match the column storage type exactly (`f64`, `i64`, `str`, `bool`, `date`, or `datetime`); no coercion is performed. `date` is an integer Unix-epoch day count in the stored `i32` range and `datetime` is an integer Unix-epoch millisecond count in the stored `i64` range. `is_missing` and `is_not_missing` do not accept a `value` field.

Only one active selection mask is stored. A single comparison or a compound group replaces the prior mask. The additive `filter_group` operation applies one-level `and` or `or` logic to 2–16 typed conditions; it does not parse nested groups or expressions:

```json
{"op":"filter_group","logic":"and","conditions":[{"column":"score","comparison":"gte","value":2.5},{"column":"group","comparison":"eq","value":"A"}]}
```

Each condition uses the same comparison set and exact storage-type rules as `filter`; missingness comparisons omit `value`, while the other comparisons require it. The condition count is capped at 16. Unknown fields, invalid logic, wrong types, missing values, or out-of-range counts fail before mutation. The existing clear form remains:

```json
{"op":"filter","clear":true}
```

The clear request accepts no other fields and fails with `E_INVALID_REQUEST` if no filter is active.

System-missing cells and user-missing codes both satisfy `is_missing` and fail `is_not_missing`. They never satisfy `eq`, `ne`, or ordered comparisons. This makes `ne` a comparison over observed values, not a way to select missing cases. Numeric comparisons use exact stored `f64` values (finite values only), with ordinary IEEE comparison semantics (`-0.0` and `+0.0` compare equal); integers, strings, booleans, dates, and datetimes use their native total ordering.

The mask is a selection snapshot computed when the operation is applied; later cell edits or missing-code metadata edits do not recompute it. Reapply the filter to refresh selection. Row sorting permutes the mask with every column so case selection remains aligned. Filter set/clear, undo, and redo are each one bounded history action and use the existing monotonic revision counter.

`run_method` and read-only `run_script` capture the current dataset, materialize an analysis view using only selected cases, and preserve the submission-time dataset ID/revision. An empty selection follows the existing method-specific empty-sample error path. Dataset row windows, dataset-column profiles, and CSV/TSV save remain raw-data views; the filter does not alter those APIs or serialized data. Filter state is session-only and is not persisted by the CSV/TSV codecs.

## Alternatives considered

- **Delete unselected rows:** rejected because it would make the operation destructive, change row indices, and require a separate row-restoration delta.
- **Evaluate arbitrary expression strings:** rejected for this bounded increment; a typed single-column predicate is easier to validate, compare across storage types, and expose safely to APP.
- **Nested expressions, parentheses, or a retained filter stack:** deferred. `filter_group` is intentionally limited to one flat AND/OR group of 2–16 predicates; one active mask is stored, and undo/redo retains the previous mask.
- **Recompute the mask on edits:** rejected because it would make the active filter's meaning change implicitly as cell/missing metadata changes. The snapshot semantics are explicit and reversible.

## Regression coverage

The `stat-data` tests cover typed comparisons, system/user-missing handling, row alignment, filter replacement with undo/redo, and atomic validation. Compound-filter coverage exercises both AND and OR, missingness, selection replacement, undo/redo, condition-count bounds, and type mismatch without mutation. The `stat-ffi` tests cover strict JSON validation (including unknown fields, nested groups, missing values, invalid logic, wrong types, and oversized groups), raw-row preservation, and filtered summary execution through `run_method`; the existing single-filter test continues to exercise `run_script`. The shared operation fixture records both `filter` and `filter_group` as supported operations.

## Validation

Exact-target hosted run [`50034156901`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50034156901) tested CORE SHA `3584dbc6f252f5bc7176b043ff96232bd46902ea` and passed `core-integration` (rustfmt, Clippy, workspace tests), `core-contract`, and `core-oracle-ols`. This includes compilation and execution of the filter regression tests. The run targeted `core`; APP jobs were skipped, and no Android/JNI/device execution is inferred. Local `cargo`, `rustc`, and `rustfmt` remain unavailable in the sandbox.

Exact-target hosted run [`50220431116`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50220431116) tested candidate SHA `0c9f0a2e18e699a66dabb8b2332a2a8ced97870d` and passed `core-integration` (rustfmt, Clippy, workspace tests), `core-contract`, and `core-oracle-ols`, compiling and running the compound-filter regressions. APP jobs and the optional polynomial diagnostic were skipped; this is host-only evidence and does not infer JNI/device execution or full C1/C2 support.
