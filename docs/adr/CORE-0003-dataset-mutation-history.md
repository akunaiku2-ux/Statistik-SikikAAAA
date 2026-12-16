# CORE-0003: Atomic dataset mutation subset and reversible history

- **Status:** accepted for the bounded C1 subset; exact-target host validation passed on CORE SHA `d5e03a2c7a47230989cdfbb414d13488ebb2d9cb` (run `49859177517`). This does not complete C1/C2 or establish Android, JNI, or device support.
- **Date:** 2026-12-16 UTC.
- **Scope:** Rust-owned `stat-data::DatasetHistory` and `stat-ffi::Session::{dataset_info,dataset_apply,dataset_undo,dataset_redo}`. This does not complete C1 or the broader C2 transformation engine.

## Decision

Implement typed, deterministic mutations as explicit JSON operations. Reject unknown fields and implicit type coercions rather than silently accepting UI payloads. Each successful mutation is one history transaction; invalid or unsupported requests do not change the dataset or revision.

`dataset_apply(dataset_id, op_json)`, `dataset_undo(dataset_id)`, and `dataset_redo(dataset_id)` return the updated `DatasetInfo` JSON, including the current `revision`, `can_undo`, and `can_redo`. The additive `dataset_info(dataset_id)` method returns the same live in-session shape without reopening the source. Row indices are zero-based; `dataset_rows` also exposes the current revision.

The supported `run_script` commands remain read-only and execute against the dataset snapshot copied at submission time. A successful script `Result` carries `dataset_id` and `dataset_revision` so callers can detect a later session edit. Runtime failure and cancellation discard all partial output and never mutate the session. After any terminal state, `dataset_info` returns the current live metadata; undo/redo continue through their existing methods and revisions.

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

This ADR deliberately does **not** claim support for compute/recode/filter/split/weight/sort/dummy generation, Parquet/SAV/DTA, sample data, or project persistence. The first seven operation names are recognized but return `E_METHOD_NOT_IMPLEMENTED` without changing state; the JSON fixture records this boundary. Transform implementation remains a C1/C2 gap and must not be inferred from the supported subset.

The current `validate_request` fix allowlist is empty: every emitted `ValidationIssue.fix` is `null`, and `error_json.suggested_actions` is an empty array. Charter A.7.5 examples are not currently enabled action IDs. No arbitrary fix payload is accepted or executed. A future non-null fix must name an explicitly allowlisted action, define an exact payload schema, and state whether it maps to an undoable `datasetApply` operation or a request-only option change.

## Validation

Exact-target host run [`49859177517`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/49859177517) against CORE code SHA `d5e03a2c7a47230989cdfbb414d13488ebb2d9cb` passed `core-integration` (rustfmt, Clippy, and all workspace tests), `core-contract`, and `core-oracle-ols`. Tests cover the 32-operation cap directly in `DatasetHistory` and through `Session`, monotonic revisions across 33 applies plus 32 undos/redos, state stability after exhausted undo/redo, live `dataset_info`, script snapshot provenance, read-only success/failure/cancellation and stable polling, fixture-driven supported/unsupported operation cases, and the empty fix allowlist. Run `49858438052` had reported only two rustfmt layout differences; these were corrected before passing run `49858749330`, then the same gates passed again with the adopted lockfile at `49859177517`. No Kotlin, JNI, Android, or device result is inferred from host Rust validation.
