# CORE-0003: Atomic dataset mutation subset and reversible history

- **Status:** accepted for the initial C1 subset; hosted exact-target validation pending.
- **Date:** 2026-12-16 UTC.
- **Scope:** Rust-owned `stat-data::DatasetHistory` and `stat-ffi::Session::{dataset_apply,dataset_undo,dataset_redo}`. This does not complete C1 or the broader C2 transformation engine.

## Decision

Implement typed, deterministic mutations as explicit JSON operations. Reject unknown fields and implicit type coercions rather than silently accepting UI payloads. Each successful mutation is one history transaction; invalid or unsupported requests do not change the dataset or revision.

`dataset_apply(dataset_id, op_json)` returns the updated `DatasetInfo` JSON, including the current `revision`, `can_undo`, and `can_redo`. `dataset_undo` and `dataset_redo` return the same shape. Row indices are zero-based. `dataset_rows` exposes the current revision, so consumers can refresh a session without reopening its source. Existing script commands remain read-only snapshots; they do not mutate dataset state on success, failure, or cancellation.

## Implemented operation forms

The following operations are implemented by this first subset:

```json
{"op":"set_measure","column":"score","measure":"scale"}
{"op":"set_value_labels","column":"group","labels":{"A":"Control","B":"Treatment"}}
{"op":"set_user_missing","column":"score","values":[99.0]}
{"op":"edit_cell","column":"score","row":0,"value":12.5}
{"op":"edit_cell","column":"score","row":1,"value":null}
{"op":"rename","column":"group","new_name":"cohort"}
{"op":"drop_column","column":"cohort"}
```

- `set_measure.measure` is exactly `nominal`, `ordinal`, or `scale`.
- `set_value_labels.labels` is an object from string keys to string labels.
- `set_user_missing.values` is a JSON array with values matching the column storage type; `null` is not a user-missing code. An empty array clears the codes.
- `edit_cell.value` must match the column storage type. `null` means system missing. There is no implicit conversion. `f64` accepts only finite JSON numbers; `i64`, `date` (integer days from Unix epoch), and `datetime` (integer milliseconds from Unix epoch) require integer JSON numbers with range checks; `str` and `bool` require JSON strings and booleans, respectively.
- `rename.new_name` must not be blank and must not duplicate another column name. `drop_column` preserves the removed column in history so undo restores its prior index and metadata.
- Unknown fields in a supported operation are `E_INVALID_REQUEST`. A recognized but not-yet-implemented operation (`compute`, `recode`, `filter`, `split`, `weight`, `sort`, or `make_dummies`) returns `E_METHOD_NOT_IMPLEMENTED`; an unknown operation name is `E_INVALID_REQUEST`.

## Revision, undo, and redo

- Imported/registered datasets start at revision 0.
- Each successful `dataset_apply`, `dataset_undo`, or `dataset_redo` advances the current revision by one; historical revisions are never restored or reused.
- A failed validation, unsupported operation, empty undo/redo stack, or exhausted revision counter does not advance the revision.
- A new successful mutation after undo clears the redo stack. `DatasetInfo.can_undo` and `can_redo` reflect the actual stacks.
- History retains at most 32 reversible operations per dataset. When the bound is exceeded, the oldest undoable action is discarded; the current dataset is not discarded.
- Operations update state atomically: validation is completed before mutation, and a failed operation leaves the data and revision unchanged. A process-level allocation failure cannot be recovered from by this in-memory facade.

## Rationale and limits

A small reversible history allows the v1 session API to support real metadata, cell-edit, rename, and drop actions without pretending that the full transform language exists. Patch-based history avoids cloning every dataset for ordinary edits; dropping a column retains only that removed column for undo. The history bound limits retained deltas. More complex row-changing transforms and expression evaluation need separate semantics and tests before they are enabled.

This ADR deliberately does **not** claim support for compute/recode/filter/split/weight/sort/dummy generation, Parquet/SAV/DTA, sample data, or project persistence. Those remain C1/C2 gaps and will continue to return explicit errors until implemented.

## Validation

Exact-target hosted Rust formatting, Clippy, workspace tests, contract checks, and OLS oracle results will be recorded here only after running them against the commit containing this implementation. No Kotlin, JNI, Android, or device result is inferred from host Rust validation.
