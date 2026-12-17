# CORE-0008: Reversible typed case filter for analysis jobs

- **Status:** implemented; exact-target host validation passed for CORE SHA `3584dbc6f252f5bc7176b043ff96232bd46902ea` on run [`50034156901`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50034156901).
- **Date:** 2026-12-16 UTC.
- **Scope:** the bounded `dataset_apply` `filter` operation, filter state in `stat-data::Dataset`, and selected-row snapshots used by `run_method` and `run_script`. This is one C2 transform increment, not full C1/C2 completion.
- **Related contract:** `docs/adr/CORE-0003-dataset-mutation-history.md`, `docs/requests/from-core/20261216-to-app-dataset-operation-contract.md`, and `rust-core/stat-ffi/tests/fixtures/dataset-operation-fix-contract.json`.

## Decision

Represent case selection as an optional Boolean mask aligned to the stored row order. A filter never deletes, renumbers, or reorders stored cases. `DatasetInfo.filter_active` reports whether a mask is active; `n_rows`, `dataset_rows`, and CSV/TSV save continue to describe/expose all stored cases. The selected-row analysis snapshot copies the selected cases and preserves column metadata without mutating the session dataset.

A comparison filter has this strict v1 JSON form:

```json
{"op":"filter","column":"score","comparison":"gt","value":2.5}
```

`column` must exist; `comparison` is exactly one of `eq`, `ne`, `lt`, `lte`, `gt`, `gte`, `is_missing`, or `is_not_missing`. For the first six comparisons, `value` is required and must match the column storage type exactly (`f64`, `i64`, `str`, `bool`, `date`, or `datetime`); no coercion is performed. `date` is an integer Unix-epoch day count in the stored `i32` range and `datetime` is an integer Unix-epoch millisecond count in the stored `i64` range. `is_missing` and `is_not_missing` do not accept a `value` field.

A single active filter is supported. Applying a new comparison replaces the prior mask. Clear it with:

```json
{"op":"filter","clear":true}
```

The clear request accepts no other fields and fails with `E_INVALID_REQUEST` if no filter is active. All other unknown or ill-typed fields are rejected before mutation.

System-missing cells and user-missing codes both satisfy `is_missing` and fail `is_not_missing`. They never satisfy `eq`, `ne`, or ordered comparisons. This makes `ne` a comparison over observed values, not a way to select missing cases. Numeric comparisons use exact stored `f64` values (finite values only), with ordinary IEEE comparison semantics (`-0.0` and `+0.0` compare equal); integers, strings, booleans, dates, and datetimes use their native total ordering.

The mask is a selection snapshot computed when the operation is applied; later cell edits or missing-code metadata edits do not recompute it. Reapply the filter to refresh selection. Row sorting permutes the mask with every column so case selection remains aligned. Filter set/clear, undo, and redo are each one bounded history action and use the existing monotonic revision counter.

`run_method` and read-only `run_script` capture the current dataset, materialize an analysis view using only selected cases, and preserve the submission-time dataset ID/revision. An empty selection follows the existing method-specific empty-sample error path. Dataset row windows, dataset-column profiles, and CSV/TSV save remain raw-data views; the filter does not alter those APIs or serialized data. Filter state is session-only and is not persisted by the CSV/TSV codecs.

## Alternatives considered

- **Delete unselected rows:** rejected because it would make the operation destructive, change row indices, and require a separate row-restoration delta.
- **Evaluate arbitrary expression strings:** rejected for this bounded increment; a typed single-column predicate is easier to validate, compare across storage types, and expose safely to APP.
- **Combine multiple predicates or retain a filter stack:** deferred. The frozen v1 subset stores one active mask; a new filter replaces it, and undo/redo retains the previous mask.
- **Recompute the mask on edits:** rejected because it would make the active filter's meaning change implicitly as cell/missing metadata changes. The snapshot semantics are explicit and reversible.

## Regression coverage

The `stat-data` tests cover typed ordering for all six storage types, every comparison operator, system/user-missing handling, selection alignment through row sorting, signed zero, filter replacement with undo/redo, clear/undo/redo, empty selection, unchanged mask selection after cell/missing-metadata edits, and atomic rejection of missing or mismatched filter values. The `stat-ffi` tests cover exact JSON value types for all six storage types, the strict JSON shape, unknown fields, malformed values, no-filter clear errors, unchanged raw row windows/profiles, `DatasetInfo.filter_active`, and filtered summary execution through both `run_method` and `run_script`, including script dataset/revision provenance. The shared operation fixture records `filter` as a supported operation. The regression sources compiled and ran in the exact-target workspace test gate below.

## Validation

Exact-target hosted run [`50034156901`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50034156901) tested CORE SHA `3584dbc6f252f5bc7176b043ff96232bd46902ea` and passed `core-integration` (rustfmt, Clippy, workspace tests), `core-contract`, and `core-oracle-ols`. This includes compilation and execution of the filter regression tests. The run targeted `core`; APP jobs were skipped, and no Android/JNI/device execution is inferred. Local `cargo`, `rustc`, and `rustfmt` remain unavailable in the sandbox.
