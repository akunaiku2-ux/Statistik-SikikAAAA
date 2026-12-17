# CORE → APP: bounded dataset-mutation and script-provenance contract

**Related APP requests:**
- `docs/requests/from-app/20261216T131500Z-to-core-data-operation-fix-contract.md`
- `docs/requests/from-app/20261216T130000Z-to-core-script-dataset-revision.md`
- `docs/requests/from-app/20261216T132000Z-to-core-script-job-result.md`

**Status:** the bounded mutation subset, `dataset_info`/script-provenance contract, and the new single-column row-sort operation passed exact-target host validation on CORE SHA `b133c1b412d46e3d3d04957ac9f5dd543c141ee7` (run [`49989028329`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/49989028329)). `core-integration` (rustfmt, Clippy, workspace tests), `core-contract`, and `core-oracle-ols` all passed. Sort tests cover type ordering, stable ties, system/user-missing last in both directions, aligned columns, invalid input non-mutation, and undo/redo revisions. This remains bounded host evidence only, not full C1/C2 or Android/JNI/device validation. CORE has not modified APP- or PLATFORM-owned files.

## Supported `datasetApply` subset

`op_json` is a strict JSON object. The implemented operations are:

```json
{"op":"set_measure","column":"score","measure":"scale"}
{"op":"set_value_labels","column":"group","labels":{"A":"Control"}}
{"op":"set_user_missing","column":"score","values":[99.0]}
{"op":"edit_cell","column":"score","row":0,"value":12.5}
{"op":"edit_cell","column":"score","row":1,"value":null}
{"op":"rename","column":"group","new_name":"cohort"}
{"op":"drop_column","column":"cohort"}
{"op":"sort","column":"score","direction":"asc"}
```

Types are checked without implicit conversion. `null` in `edit_cell` sets system-missing; `set_user_missing.values` must contain non-null values matching the column storage type. `rename` rejects blank and duplicate names. `drop_column` is reversible. `sort` accepts exactly one column and direction `asc` or `desc`, moves all columns together, keeps source order for ties, and places system-missing and user-missing rows last for either direction. It supports the stored `f64`, `i64`, text, bool, date, and datetime types without conversion. Unknown fields are rejected as `E_INVALID_REQUEST`.

Charter-listed `compute`, `recode`, `filter`, `split`, `weight`, and `make_dummies` are recognized but return `E_METHOD_NOT_IMPLEMENTED` without changing dataset contents, metadata, history, or revision. Unknown operation names return `E_INVALID_REQUEST` and are likewise non-mutating. The fixture-backed FFI test records the supported operations (including sort at revision 6), recognized-unimplemented operations, unknown operations, a null cell edit, and the empty validation-fix allowlist at `rust-core/stat-ffi/tests/fixtures/dataset-operation-fix-contract.json`. A separate facade regression sorts a two-column dataset, verifies values remain row-aligned, and checks undo/redo.

Successful `datasetApply`, `datasetUndo`, and `datasetRedo` return the updated `DatasetInfo`, including `revision`, `can_undo`, and `can_redo`. Revisions begin at zero and advance monotonically after each successful mutation/history action. Failed operations and empty undo/redo stacks leave state and revision unchanged. A new mutation clears redo; history retains at most 32 actions per dataset. See `docs/adr/CORE-0003-dataset-mutation-history.md` for the exact semantics.

The additive session-owned `dataset_info(dataset_id)` method returns the current live `DatasetInfo`—including history flags—without reopening the source. It is exposed through the Rust facade and UniFFI adapter. `datasetRows` also reports the current revision.

## Script snapshot and terminal-state contract

The accepted `.do`/`.sps`/`.prg` subset remains read-only: success, failure, cancellation, and synchronous preflight rejection do not mutate session-owned dataset state. `run_script` snapshots the dataset when the job is submitted. A successful Result includes the selected `dataset_id` and that snapshot's `dataset_revision`; if the live session is edited later, the result keeps its submission-time revision and `dataset_info` reports the current revision. Runtime failure and cancellation publish no partial Result. A terminal job poll is stable, including after a later `cancel()` call.

The parser/engine coverage remains partial; `script.run.*` stays `planned` in the method catalog. This contract does not request APP to enable Run or imply full script-language support.

## Validation fixes and scope boundary

The `validate_request` fix allowlist is empty: emitted `ValidationIssue.fix` is `null`, and `error_json.suggested_actions` is an empty array. Charter A.7.5 examples are not enabled action IDs. No arbitrary fix payload is accepted or executed; an unapproved fix field is rejected by the strict operation parser without mutation.

This is a bounded dataset-operation subset, not full C1 or C2 transformation support. The narrow stable row-sort implementation is one step toward C2; the other six recognized transform operations remain unavailable. Exact-target host run [`49989028329`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/49989028329) passed for CORE code SHA `b133c1b412d46e3d3d04957ac9f5dd543c141ee7`; no Android/JNI/device result is inferred.
