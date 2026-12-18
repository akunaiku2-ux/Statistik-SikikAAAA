# CORE-0010: Reversible Split Group and grouped analysis output

- **Status:** implemented; exact-target hosted CORE validation passed on code SHA `c6f53ba7d26c16c4af7276586c4bf96fdba20705` in run [`50051115782`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50051115782).
- **Date:** 2026-12-16 UTC.
- **Scope:** the bounded `datasetApply` `split` operation, reversible split-column state in `stat-data::DatasetHistory`, and grouped output for implemented `run_method` and read-only `run_script` analyses. This is one C2 increment; it does not complete C1/C2 or implement Weight Cases.
- **Related decisions:** `docs/adr/CORE-0003-dataset-mutation-history.md`, `docs/adr/CORE-0006-safe-numeric-compute.md`, `docs/adr/CORE-0007-typed-recode.md`, `docs/adr/CORE-0008-typed-case-filter.md`, `docs/adr/CORE-0009-typed-dummy-columns.md`, and `docs/requests/from-core/20261216-to-app-dataset-operation-contract.md`.

## Decision

Add a strict, reversible split-column configuration:

```json
{"op":"split","columns":["region","year"]}
```

Only `op` and `columns` are accepted. `columns` is required and is an ordered array of unique, nonblank names for existing columns; no more than eight columns may be selected. The empty array clears the configuration. Invalid fields, names, duplicates, or excess columns fail before state or revision changes. Applying, undoing, and redoing the setting each use one existing bounded history action and the monotonic dataset revision. Split state is exposed as column indices in `DatasetInfo.split_cols`. Renaming a split column keeps its index; dropping a column removes its split reference and adjusts later indices, with undo/redo restoring the prior configuration.

Split configuration never changes stored rows, values, row indices, metadata, or the active case-filter mask. It is session state and is not serialized by CSV/TSV. For analysis, `run_method` and `run_script` first capture the existing selected-row snapshot, then partition only those selected rows. Dataset row windows and exports remain views of the raw stored data.

## Typed groups and resource bounds

Group keys use each column's stored type (`f64`, `i64`, `str`, `bool`, `date`, or `datetime`) without coercion. Keys are sorted lexicographically by the configured column order and ascending native value order; missing sorts last at each key position. System-missing and user-missing cells share one missing key. Finite `f64` positive and negative zero are one key. Row order within each group remains the source snapshot order. Thus group numbering and output ordering are deterministic for a given typed snapshot.

One analysis snapshot may emit at most 1,024 distinct groups. Exceeding the limit fails the job with the existing invalid-request mapping. Group construction retains typed keys and source row indices, not copies of every group's full dataset. Only the current group is materialized as an analysis dataset; it is released before the next group is run. Cancellation is checked during group construction and row materialization and follows the existing `E_CANCELLED` terminal-job behavior.

## Result and failure behavior

Each implemented method is executed through the existing engine on each materialized group, rather than duplicating method logic. The grouped response keeps the ordinary result header and top-level result shape. Every result block receives a `split_group` object containing its 1-based deterministic group index and a `keys` object mapping each configured column name to its typed JSON value (`null` for either missing kind). Block IDs are prefixed with `split_group_<index>_`; warnings are also tagged with their group context. `run_script` applies its existing command-index ID prefix and metadata around the same grouped method results.

The job is atomic from the caller's perspective: blocks are accumulated privately and are published only after every group succeeds. A failure or cancellation in any group publishes no partial `Result` and does not mutate dataset state. A subgroup with no valid analysis observations follows the underlying method's existing error path (`E_NOT_ENOUGH_OBS`); it is not silently omitted. An empty filtered snapshot likewise goes through normal method validation rather than falling back to unfiltered rows.

This behavior only groups methods already implemented by CORE; it does not make planned methods available, infer weights, or claim full Split/Weight or full C1/C2 support.

## Alternatives considered

- **Coerce keys to strings or compare display labels:** rejected because distinct typed values can collide and ordering would depend on formatting rather than the stored data type.
- **Materialize all grouped datasets together:** rejected because it duplicates every column for every group and scales memory with the full grouped dataset count. The implementation retains group row indices and materializes one group at a time.
- **Skip empty or failed subgroups:** rejected because it would hide an analysis error and could publish a misleading subset. The existing method error is returned atomically for the whole job.
- **Implement separate grouped summary/OLS algorithms:** rejected so grouped calculations preserve the behavior and validation of the existing engine methods.

## Regression coverage

`stat-data` tests cover native ordering for all six storage types, signed zero, system/user-missing coalescing, multi-column groups, selected-row filtering, source-row order, lazy materialization, stale-snapshot rejection, cancellation, split-column limits, the 1,024-group limit, invalid indexes, and reversible configuration through rename/drop/undo/redo. `stat-ffi` tests cover strict parsing and fixture revisions, grouped descriptive and OLS output, deterministic context and block IDs, script integration, filter application, empty-filter behavior, all-missing subgroup atomic failure, group-limit atomic failure, and cancellation without a partial result.

## Validation

Exact-target hosted run [`50051115782`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50051115782) tested CORE SHA `c6f53ba7d26c16c4af7276586c4bf96fdba20705` and passed `core-integration` (rustfmt, Clippy, workspace tests), `core-contract`, and `core-oracle-ols`. This covers the Split Group parser/history fixture, grouped summary/OLS/script results, filtering, all-missing subgroup failure atomicity, group limits, cancellation tests, and the existing regressions in the target tree. It is host-only evidence; it does not infer Android/JNI/device execution or license approval.
