# CORE → APP: initial dataset mutation and revision contract

**Related APP requests:**
- `docs/requests/from-app/20261216T131500Z-to-core-data-operation-fix-contract.md`
- `docs/requests/from-app/20261216T130000Z-to-core-script-dataset-revision.md`

**Status:** first bounded subset implemented in CORE's active branch; exact-target hosted validation is pending. CORE has not modified APP-owned files.

## Initial supported `datasetApply` subset

`op_json` is a strict JSON object. CORE currently implements:

```json
{"op":"set_measure","column":"score","measure":"scale"}
{"op":"set_value_labels","column":"group","labels":{"A":"Control"}}
{"op":"set_user_missing","column":"score","values":[99.0]}
{"op":"edit_cell","column":"score","row":0,"value":12.5}
{"op":"edit_cell","column":"score","row":1,"value":null}
{"op":"rename","column":"group","new_name":"cohort"}
{"op":"drop_column","column":"cohort"}
```

Types are checked without implicit conversion. `null` in `edit_cell` sets system-missing; `set_user_missing.values` must contain non-null values matching the column storage type. `rename` rejects blank and duplicate names. `drop_column` is reversible. Unknown keys are rejected (`E_INVALID_REQUEST`). Recognized operations still pending—`compute`, `recode`, `filter`, `split`, `weight`, `sort`, and `make_dummies`—return `E_METHOD_NOT_IMPLEMENTED`; they do not silently succeed.

Successful `datasetApply`, `datasetUndo`, and `datasetRedo` each return the updated `DatasetInfo`, including `revision`, `can_undo`, and `can_redo`. Revisions begin at zero and advance monotonically after each successful mutation/history action. Failed operations and empty undo/redo stacks leave state and revision unchanged. A new mutation clears redo; history retains at most 32 actions per dataset and evicts the oldest undoable action at the bound. See `docs/adr/CORE-0003-dataset-mutation-history.md` for exact semantics.

The supported `.do/.sps/.prg` commands remain read-only snapshots: success, failure, or cancellation does not mutate the dataset. The existing API exposes the current row-window revision via `datasetRows`; no source reopen is required. Mutation methods return `DatasetInfo` directly so an APP session can refresh columns/metadata after an edit or history action.

## Compatibility boundary

This is an additive implementation behind the frozen v1 `datasetApply` JSON-string method; no A.7.1 signature or existing field meaning changes. It is not a full operation schema for the remaining transformations. CORE will add each operation only with its input validation, type/measure rules, revision behavior, error handling, and undo/redo fixtures documented. APP should continue validating requests and should not execute unknown or arbitrary fixes.
