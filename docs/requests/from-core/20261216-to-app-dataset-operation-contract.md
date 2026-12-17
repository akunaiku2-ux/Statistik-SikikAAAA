# CORE → APP: bounded dataset-mutation and script-provenance contract

**Related APP requests:**
- `docs/requests/from-app/20261216T131500Z-to-core-data-operation-fix-contract.md`
- `docs/requests/from-app/20261216T130000Z-to-core-script-dataset-revision.md`
- `docs/requests/from-app/20261216T132000Z-to-core-script-job-result.md`

**Status:** the previous seven-operation mutation subset, `dataset_info`/script-provenance contract, and stable row-sort passed exact-target host validation on CORE SHA `6626268c5cb557f024b0b14c6d118629d408fe49` (run [`49998998559`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/49998998559)); that run predates numeric `compute`. The bounded numeric `compute` follow-up and regression fixtures passed exact-target host run [`50002132004`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50002132004) on CORE SHA `28d0053120b5014975ffb1c2641c45f9f00669f3`: `core-integration` (rustfmt, Clippy, workspace tests), `core-contract`, and `core-oracle-ols` all passed. All reported evidence is host-only, not full C1/C2 or Android/JNI/device validation. CORE has not modified APP- or PLATFORM-owned files.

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
{"op":"compute","new_column":"log_income","expression":"ln(income)"}
```

### Bounded `compute` expression subset

`compute` creates a new `f64`/Scale column and never overwrites an existing column. Its strict request shape is `{"op":"compute","new_column":"<unique name>","expression":"<expression>"}`. The expression parser is a small, non-evaluating grammar: finite decimal/scientific numeric literals, numeric `f64`/`i64` column names, backtick-quoted column names (double a backtick to escape it), unary `+`/`-`, `+ - * /`, parentheses, and unary `abs`, `exp`, `ln`, `log10`, and `sqrt` functions (function names are case-insensitive). Standard arithmetic precedence applies; there is no exponentiation operator, assignment, comparison, conditional, or code execution. `lag`, `diff`, `zscore`, `dummy`, and all other unlisted functions are rejected.

System-missing values, user-missing codes, division by zero, out-of-domain `ln`/`log10`/`sqrt`, and non-finite arithmetic results propagate as system-missing (`null`) in the new column; a computed column has no user-missing codes. Non-numeric columns and malformed/unknown references reject the whole request without mutation. `i64` inputs are accepted only when every non-user-missing input value is within ±9,007,199,254,740,992 (exactly representable as `f64`); larger values fail with `E_TYPE_MISMATCH` rather than silently losing input precision. No label/measure metadata is inferred from source columns. The parser bounds expressions to 4,096 bytes, 64 nested levels, and 256 syntax nodes. The column is added atomically to `DatasetHistory`; undo removes it and redo restores it, with the normal monotonic revision behavior. See `docs/adr/CORE-0006-safe-numeric-compute.md` for the current narrow scope and follow-up gaps.

Types are checked without implicit conversion. `null` in `edit_cell` sets system-missing; `set_user_missing.values` must contain non-null values matching the column storage type. `rename` rejects blank and duplicate names. `drop_column` is reversible. `sort` accepts exactly one column and direction `asc` or `desc`, moves all columns together, keeps source order for ties, and places system-missing and user-missing rows last for either direction. It supports the stored `f64`, `i64`, text, bool, date, and datetime types without conversion. Unknown fields are rejected as `E_INVALID_REQUEST`.

The other five Charter-listed transforms (`recode`, `filter`, `split`, `weight`, and `make_dummies`) are recognized but return `E_METHOD_NOT_IMPLEMENTED` without changing dataset contents, metadata, history, or revision. Unknown operation names return `E_INVALID_REQUEST` and are likewise non-mutating. The fixture-backed FFI test records the supported operations (including sort at revision 6 and compute at revision 7), recognized-unimplemented operations, invalid/unknown operations, a null cell edit, and the empty validation-fix allowlist at `rust-core/stat-ffi/tests/fixtures/dataset-operation-fix-contract.json`. Dedicated compute regressions cover safe arithmetic, missingness, strict parsing, atomic failure, and undo/redo.

Successful `datasetApply`, `datasetUndo`, and `datasetRedo` return the updated `DatasetInfo`, including `revision`, `can_undo`, and `can_redo`. Revisions begin at zero and advance monotonically after each successful mutation/history action. Failed operations and empty undo/redo stacks leave state and revision unchanged. A new mutation clears redo; history retains at most 32 actions per dataset. See `docs/adr/CORE-0003-dataset-mutation-history.md` for the exact semantics.

The additive session-owned `dataset_info(dataset_id)` method returns the current live `DatasetInfo`—including history flags—without reopening the source. It is exposed through the Rust facade and UniFFI adapter. `datasetRows` also reports the current revision.

## Script snapshot and terminal-state contract

The accepted `.do`/`.sps`/`.prg` subset remains read-only: success, failure, cancellation, and synchronous preflight rejection do not mutate session-owned dataset state. `run_script` snapshots the dataset when the job is submitted. A successful Result includes the selected `dataset_id` and that snapshot's `dataset_revision`; if the live session is edited later, the result keeps its submission-time revision and `dataset_info` reports the current revision. Runtime failure and cancellation publish no partial Result. A terminal job poll is stable, including after a later `cancel()` call.

The parser/engine coverage remains partial; `script.run.*` stays `planned` in the method catalog. This contract does not request APP to enable Run or imply full script-language support.

## Validation fixes and scope boundary

The `validate_request` fix allowlist is empty: emitted `ValidationIssue.fix` is `null`, and `error_json.suggested_actions` is an empty array. Charter A.7.5 examples are not enabled action IDs. No arbitrary fix payload is accepted or executed; an unapproved fix field is rejected by the strict operation parser without mutation.

This remains a bounded dataset-operation subset, not full C1 or C2 transformation support. Stable row sorting and numeric `compute` are narrow C2 steps; the five other recognized transforms, broad expression functions, additional codecs, and project persistence remain unavailable. Exact-target run [`50002132004`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50002132004) validates CORE code SHA `28d0053120b5014975ffb1c2641c45f9f00669f3` on the host. No Android/JNI/device result is inferred.
