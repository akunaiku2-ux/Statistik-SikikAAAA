# CORE-0003: Atomic dataset mutation subset and reversible history

- **Status:** accepted for the bounded dataset-operation subset. The earlier exact-target run [`49998998559`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/49998998559) on CORE SHA `6626268c5cb557f024b0b14c6d118629d408fe49` validates row sorting/history only and predates numeric `compute`. The compute follow-up passed exact-target host run [`50002132004`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50002132004) on CORE SHA `28d0053120b5014975ffb1c2641c45f9f00669f3`. Neither completes C1/C2 or establishes Android, JNI, or device support.
- **Date:** 2026-12-16 UTC.
- **Scope:** Rust-owned `stat-data::DatasetHistory` and `stat-ffi::Session::{dataset_info,dataset_apply,dataset_undo,dataset_redo}`. Stable single-key sorting and bounded numeric `compute` are narrow C2 increments; neither completes C1 or the broader C2 transformation engine.

## Decision

Implement typed, deterministic mutations as explicit JSON operations. Reject unknown fields and implicit type coercions rather than silently accepting UI payloads. Each successful mutation is one history transaction; invalid or unsupported requests do not change the dataset or revision. The single-column `sort` operation reorders every column together using a validated row permutation.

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
{"op":"sort","column":"score","direction":"asc"}
{"op":"compute","new_column":"log_income","expression":"ln(income)"}
```

- `set_measure.measure` is exactly `nominal`, `ordinal`, or `scale`.
- `set_value_labels.labels` is an object from string keys to string labels.
- `set_user_missing.values` is a JSON array with values matching the column storage type; `null` is not a user-missing code. An empty array clears the codes.
- `edit_cell.value` must match the column storage type. `null` means system missing. There is no implicit conversion. `f64` accepts only finite JSON numbers; `i64`, `date` (integer days from Unix epoch), and `datetime` (integer milliseconds from Unix epoch) require integer JSON numbers with range checks; `str` and `bool` require JSON strings and booleans, respectively.
- `rename.new_name` must not be blank and must not duplicate another column name. `drop_column` preserves the removed column in history so undo restores its prior index and metadata.
- `sort.direction` is exactly `asc` or `desc`. Sorting is by one existing column; `f64`, `i64`, text, bool, date, and datetime values use their storage-type order without coercion. System-missing and user-missing rows sort last in either direction. Equal keys (including missing rows) retain their prior row order, and every column remains row-aligned. The inverse row permutation is stored in bounded history for undo/redo.
- Unknown fields in a supported operation are `E_INVALID_REQUEST`. The bounded numeric `compute` subset is specified in CORE-0006. The five other recognized but not-yet-implemented operations (`recode`, `filter`, `split`, `weight`, and `make_dummies`) return `E_METHOD_NOT_IMPLEMENTED`; an unknown operation name is `E_INVALID_REQUEST`.

## Revision, undo, and redo

- Imported/registered datasets start at revision 0.
- Each successful `dataset_apply`, `dataset_undo`, or `dataset_redo` advances the current revision by one; historical revisions are never restored or reused.
- A failed validation, unsupported operation, empty undo/redo stack, or exhausted revision counter does not advance the revision.
- A new successful mutation after undo clears the redo stack. `DatasetInfo.can_undo` and `can_redo` reflect the actual stacks.
- History retains at most 32 reversible operations per dataset. When the bound is exceeded, the oldest undoable action is discarded; the current dataset is not discarded.
- Operations update state atomically: validation is completed before mutation, and a failed operation leaves the data and revision unchanged. A process-level allocation failure cannot be recovered from by this in-memory facade.

## Rationale and limits

A small reversible history allows the v1 session API to support metadata, cell-edit, rename, drop, and stable row-sort actions without pretending that the full transform language exists. Patch-based history avoids cloning every dataset for ordinary edits; dropping a column retains only that removed column for undo, while sort retains a row permutation rather than cloning column data. The history bound limits retained deltas. Filtering, row creation/deletion, and broader/vectorized expression evaluation need separate semantics and tests; the bounded scalar arithmetic subset is specified separately in CORE-0006.

This ADR deliberately does **not** claim full support for expression-based compute/recode/filter/split/weight/dummy generation, Parquet/SAV/DTA, sample data, or project persistence. Only the bounded numeric-expression `compute` subset is implemented; its grammar and limits are specified separately in `docs/adr/CORE-0006-safe-numeric-compute.md`. The five broader recognized transforms (`recode`, `filter`, `split`, `weight`, and `make_dummies`) still return `E_METHOD_NOT_IMPLEMENTED` without changing state. The narrow compute subset does not imply `lag`/`diff`/`zscore`/`dummy`, filtering, or full C2 support.

The current `validate_request` fix allowlist is empty: every emitted `ValidationIssue.fix` is `null`, and `error_json.suggested_actions` is an empty array. Charter A.7.5 examples are not currently enabled action IDs. No arbitrary fix payload is accepted or executed. A future non-null fix must name an explicitly allowlisted action, define an exact payload schema, and state whether it maps to an undoable `datasetApply` operation or a request-only option change.

## Validation

Exact-target host run [`50002132004`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50002132004) against CORE code SHA `28d0053120b5014975ffb1c2641c45f9f00669f3` passed `core-integration` (rustfmt, Clippy, all workspace tests), `core-contract`, and `core-oracle-ols`. It includes the earlier stable asc/desc sort/history coverage plus atomic computed-column add/undo/redo, bounded arithmetic/functions, escaped quoted identifiers, system/user-missing behavior, domain/overflow handling, exact `i64` input bounds, malformed/extra-field rejection, resource limits, and the fixture-backed compute at revision 7. Earlier exact-target run `49998998559` validates only the pre-compute code at SHA `6626268c5cb557f024b0b14c6d118629d408fe49`. APP jobs were skipped for target `core`; no Kotlin, JNI, Android, or device result is inferred.
