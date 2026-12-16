# CORE → APP: bounded dataset-mutation and script-provenance contract

**Related APP requests:**
- `docs/requests/from-app/20261216T131500Z-to-core-data-operation-fix-contract.md`
- `docs/requests/from-app/20261216T130000Z-to-core-script-dataset-revision.md`
- `docs/requests/from-app/20261216T132000Z-to-core-script-job-result.md`

**Status:** the bounded mutation subset and `dataset_info`/script-provenance contract passed exact-target host validation at CORE code SHA `c97f98286dbe80bbda3f48ef5adbb3250b4868a3` (run `49861867454`). This run includes tests that enforce the 32-action history cap through both `DatasetHistory` and the `Session` facade, monotonic revisions through undo/redo, and non-mutating exhausted stacks. Run `49856551214` is earlier exact-target evidence at `be66776104089adbc4d9356f73e8737decddaff4`; run `49845184413` covers the baseline at `df4698e3825a3ac03fa484af6a22d69685bc1619`. This remains bounded host evidence only, not full C1/C2 or Android/JNI/device validation. CORE has not modified APP- or PLATFORM-owned files.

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
```

Types are checked without implicit conversion. `null` in `edit_cell` sets system-missing; `set_user_missing.values` must contain non-null values matching the column storage type. `rename` rejects blank and duplicate names. `drop_column` is reversible. Unknown fields are rejected as `E_INVALID_REQUEST`.

Charter-listed `compute`, `recode`, `filter`, `split`, `weight`, `sort`, and `make_dummies` are recognized but return `E_METHOD_NOT_IMPLEMENTED` without changing dataset contents, metadata, history, or revision. Unknown operation names return `E_INVALID_REQUEST` and are likewise non-mutating. The fixture-backed FFI test records supported operations, recognized-unimplemented operations, unknown operations, a null cell edit, and the empty validation-fix allowlist at `rust-core/stat-ffi/tests/fixtures/dataset-operation-fix-contract.json`.

Successful `datasetApply`, `datasetUndo`, and `datasetRedo` return the updated `DatasetInfo`, including `revision`, `can_undo`, and `can_redo`. Revisions begin at zero and advance monotonically after each successful mutation/history action. Failed operations and empty undo/redo stacks leave state and revision unchanged. A new mutation clears redo; history retains at most 32 actions per dataset. See `docs/adr/CORE-0003-dataset-mutation-history.md` for the exact semantics.

The additive session-owned `dataset_info(dataset_id)` method returns the current live `DatasetInfo`—including history flags—without reopening the source. It is exposed through the Rust facade and UniFFI adapter. `datasetRows` also reports the current revision.

## Script snapshot and terminal-state contract

The accepted `.do`/`.sps`/`.prg` subset remains read-only: success, failure, cancellation, and synchronous preflight rejection do not mutate session-owned dataset state. `run_script` snapshots the dataset when the job is submitted. A successful Result includes the selected `dataset_id` and that snapshot's `dataset_revision`; if the live session is edited later, the result keeps its submission-time revision and `dataset_info` reports the current revision. Runtime failure and cancellation publish no partial Result. A terminal job poll is stable, including after a later `cancel()` call.

The parser/engine coverage remains partial; `script.run.*` stays `planned` in the method catalog. This contract does not request APP to enable Run or imply full script-language support.

## Validation fixes and scope boundary

The `validate_request` fix allowlist is empty: emitted `ValidationIssue.fix` is `null`, and `error_json.suggested_actions` is an empty array. Charter A.7.5 examples are not enabled action IDs. No arbitrary fix payload is accepted or executed; an unapproved fix field is rejected by the strict operation parser without mutation.

This is a bounded C1 dataset-operation subset, not full C1 or C2 transformation support. No additional charter operations are implied by the behavior above. Exact-target host run `49861867454` passed for code SHA `c97f98286dbe80bbda3f48ef5adbb3250b4868a3`; no Android/JNI/device result is inferred.
