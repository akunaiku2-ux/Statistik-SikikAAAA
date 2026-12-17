# CORE → APP: bounded dataset-mutation and script-provenance contract

**Related APP requests:**
- `docs/requests/from-app/20261216T131500Z-to-core-data-operation-fix-contract.md`
- `docs/requests/from-app/20261216T130000Z-to-core-script-dataset-revision.md`
- `docs/requests/from-app/20261216T132000Z-to-core-script-job-result.md`

**Status:** the bounded dataset-mutation subset includes a typed single-predicate `filter` and typed `make_dummies` implementation. Exact-target host run [`50040509316`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50040509316) tested CORE code SHA `e51c12690ff22097c6f68d4af017f84f8d46400c` and passed `core-integration` (rustfmt, Clippy, workspace tests), `core-contract`, and `core-oracle-ols`, including dummy-column parsing, atomic multi-column history, fixture metadata/value checks, and prior filter regressions. Earlier exact-target runs [`50034156901`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50034156901), [`50028682320`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50028682320), [`50024244117`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50024244117), [`49998998559`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/49998998559), and [`50002132004`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50002132004) cover earlier filter, rebased baseline, recode, sort/history, and compute increments. Host-only evidence does not imply full C1/C2 or Android/JNI/device validation. CORE has not modified APP- or PLATFORM-owned files.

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
{"op":"filter","column":"score","comparison":"gt","value":2.5}
{"op":"filter","clear":true}
{"op":"compute","new_column":"log_income","expression":"ln(income)"}
{"op":"recode","column":"group","new_column":"group_code","target_type":"i64","rules":[{"from":"Control","to":0},{"from":"Treatment","to":1}],"otherwise":"missing"}
```

### Bounded `compute` expression subset

`compute` creates a new `f64`/Scale column and never overwrites an existing column. Its strict request shape is `{"op":"compute","new_column":"<unique name>","expression":"<expression>"}`. The expression parser is a small, non-evaluating grammar: finite decimal/scientific numeric literals, numeric `f64`/`i64` column names, backtick-quoted column names (double a backtick to escape it), unary `+`/`-`, `+ - * /`, parentheses, and unary `abs`, `exp`, `ln`, `log10`, and `sqrt` functions (function names are case-insensitive). Standard arithmetic precedence applies; there is no exponentiation operator, assignment, comparison, conditional, or code execution. `lag`, `diff`, `zscore`, `dummy`, and all other unlisted functions are rejected.

System-missing values, user-missing codes, division by zero, out-of-domain `ln`/`log10`/`sqrt`, and non-finite arithmetic results propagate as system-missing (`null`) in the new column; a computed column has no user-missing codes. Non-numeric columns and malformed/unknown references reject the whole request without mutation. `i64` inputs are accepted only when every non-user-missing input value is within ±9,007,199,254,740,992 (exactly representable as `f64`); larger values fail with `E_TYPE_MISMATCH` rather than silently losing input precision. No label/measure metadata is inferred from source columns. The parser bounds expressions to 4,096 bytes, 64 nested levels, and 256 syntax nodes. The column is added atomically to `DatasetHistory`; undo removes it and redo restores it, with the normal monotonic revision behavior. See `docs/adr/CORE-0006-safe-numeric-compute.md` for the current narrow scope and follow-up gaps.

### Bounded typed `filter` subset

`filter` maintains one active selection mask and does not delete, renumber, or reorder stored rows. A typed comparison uses `{"op":"filter","column":"score","comparison":"gt","value":2.5}`; an active filter is cleared only by `{"op":"filter","clear":true}`. The comparison is exactly one of `eq`, `ne`, `lt`, `lte`, `gt`, `gte`, `is_missing`, or `is_not_missing`. The first six require a non-null value that matches the selected column's storage type exactly; the two missingness comparisons reject a `value` field. `date` uses integer Unix-epoch day counts in the stored `i32` range and `datetime` uses integer Unix-epoch milliseconds in `i64` range. String and boolean comparisons use their native ordering. Non-finite filter values and implicit conversions are rejected.

System-missing and user-missing cells both satisfy `is_missing` and fail `is_not_missing`; they never satisfy `eq`, `ne`, or ordered comparisons. An active filter is one saved mask, and a new filter replaces it; `clear:true` without an active filter fails without changing revision. Cell or user-missing edits do not recompute the mask; reapply the filter to refresh it. Sorting permutes the mask with rows. Apply, clear, undo, and redo use the existing bounded history and monotonic revision behavior.

`DatasetInfo.filter_active` reflects the session state, but `n_rows`, row windows, column profiles, and CSV/TSV saves continue to describe the full raw dataset. `run_method` and read-only `run_script` build a selected-row analysis snapshot at submission and keep the original dataset ID/revision; an empty selection follows the method's normal empty-sample error path. The filter is session-only and is not serialized by CSV/TSV. See `docs/adr/CORE-0008-typed-case-filter.md` for the exact choices and trade-offs.

### Bounded typed `recode` subset

`recode` appends a new column and never overwrites the source. Its strict request shape is `{"op":"recode","column":"<source>","new_column":"<unique name>","target_type":"f64|i64|str|bool|date|datetime","rules":[{"from":<typed source value>,"to":<typed target value or null>}],"otherwise":"missing|keep"}`. Only these fields are accepted. `new_column` must be nonblank and unique. `rules` must contain 1–256 unique typed `from` values; `from` cannot be `null`, `to` may be `null`, and `f64` signed zeros compare as the same rule key. `from` must exactly match the source storage type and non-null `to` must exactly match `target_type`; no implicit conversion is performed. `date` values are integer Unix-epoch day counts in the stored `i32` range, and `datetime` values are integer Unix-epoch milliseconds in `i64` range.

System-missing source cells remain missing and cannot be matched by a rule. User-missing codes are typed source values: an explicit rule maps them to its `to` value (or system-missing), while unmatched user-missing codes remain user-missing only under `otherwise:"keep"`. `otherwise:"missing"` maps unmatched observed values to system-missing. `otherwise:"keep"` copies unmatched values only when source and target storage types match; it retains the metadata for unmapped user-missing codes. For all other cases the new column has no user-missing codes. No label, value-label, or measure metadata is inferred; `Column::new` supplies the target type's default measure. Invalid shape/fields/rules/fallbacks or duplicate names reject atomically; wrong-typed `from`/`to` values fail with `E_TYPE_MISMATCH`. The new column is one reversible `DatasetHistory` action with normal monotonic apply/undo/redo revisions. See `docs/adr/CORE-0007-typed-recode.md` for the detailed grammar and tested behavior.

### Bounded typed `make_dummies` subset

`make_dummies` accepts the strict shape `{"op":"make_dummies","column":"<source>","prefix":"<optional prefix>","drop_first":false,"include_missing":false}`. Only those five fields are allowed. `column` is required and must name an existing source; `prefix` defaults to the source name and, when present, must be a nonblank string. `drop_first` and `include_missing` must be booleans when supplied and default to false. There are no implicit type conversions.

The operation accepts all six stored column types. It deduplicates the observed typed values after excluding system-missing and user-missing cells, then sorts levels deterministically by native type order (numeric order for `f64`, `i64`, date, and datetime; lexical string order; false before true). Floating signed zeros form one level. Generated indicators are appended as Bool/Nominal columns named `<prefix>_level_<n>`; level numbers follow the full sorted list, including when the lowest level is omitted by `drop_first:true`. Labels are `<source> = <typed-value-debug-representation>`. If requested, `<prefix>_missing` is appended last and is true for both kinds of missing source cell. Generated booleans have no missing values or user-missing codes. The original source and row order remain unchanged.

The output is one atomic `AddColumns` history action: undo removes every generated column together, and redo restores them together. Duplicate names/collisions, malformed fields, zero-output requests, more than 256 observed levels, or more than 256 output columns reject the whole operation without changing revision or contents. Detailed semantics and alternatives are in `docs/adr/CORE-0009-typed-dummy-columns.md`.

Types are checked without implicit conversion. `null` in `edit_cell` sets system-missing; `set_user_missing.values` must contain non-null values matching the column storage type. `rename` rejects blank and duplicate names. `drop_column` is reversible. `sort` accepts exactly one column and direction `asc` or `desc`, moves all columns together, keeps source order for ties, and places system-missing and user-missing rows last for either direction. It supports the stored `f64`, `i64`, text, bool, date, and datetime types without conversion. Unknown fields are rejected as `E_INVALID_REQUEST`.

The two other Charter-listed transforms (`split` and `weight`) remain recognized but return `E_METHOD_NOT_IMPLEMENTED` without changing dataset contents, metadata, history, or revision. Unknown operation names return `E_INVALID_REQUEST` and are likewise non-mutating. The fixture-backed FFI test records 12 successful operation requests across 11 operation types (including sort at revision 6, compute at revision 7, recode at revision 8, rename/drop at revisions 9–10, filter at revision 11, and `make_dummies` at revision 12), recognized-unimplemented operations, invalid/unknown operations, a null cell edit, and the empty validation-fix allowlist at `rust-core/stat-ffi/tests/fixtures/dataset-operation-fix-contract.json`. Compute, recode, filter, and dummy-generation regressions cover strict parsing, missingness, atomic failure, relevant analysis behavior, metadata, and undo/redo.

Successful `datasetApply`, `datasetUndo`, and `datasetRedo` return the updated `DatasetInfo`, including `revision`, `can_undo`, and `can_redo`. Revisions begin at zero and advance monotonically after each successful mutation/history action. Failed operations and empty undo/redo stacks leave state and revision unchanged. A new mutation clears redo; history retains at most 32 actions per dataset. See `docs/adr/CORE-0003-dataset-mutation-history.md` for the exact semantics.

The additive session-owned `dataset_info(dataset_id)` method returns the current live `DatasetInfo`—including history flags—without reopening the source. It is exposed through the Rust facade and UniFFI adapter. `datasetRows` also reports the current revision.

## Script snapshot and terminal-state contract

The accepted `.do`/`.sps`/`.prg` subset remains read-only: success, failure, cancellation, and synchronous preflight rejection do not mutate session-owned dataset state. `run_script` snapshots the dataset when the job is submitted. A successful Result includes the selected `dataset_id` and that snapshot's `dataset_revision`; if the live session is edited later, the result keeps its submission-time revision and `dataset_info` reports the current revision. Runtime failure and cancellation publish no partial Result. A terminal job poll is stable, including after a later `cancel()` call.

The parser/engine coverage remains partial; `script.run.*` stays `planned` in the method catalog. This contract does not request APP to enable Run or imply full script-language support.

## Validation fixes and scope boundary

The `validate_request` fix allowlist is empty: emitted `ValidationIssue.fix` is `null`, and `error_json.suggested_actions` is an empty array. Charter A.7.5 examples are not enabled action IDs. No arbitrary fix payload is accepted or executed; an unapproved fix field is rejected by the strict operation parser without mutation.

This remains a bounded dataset-operation subset, not full C1 or C2 transformation support. Stable row sorting, numeric `compute`, typed append-only `recode`, the single-predicate `filter`, and typed `make_dummies` are narrow C2 steps; `split`, `weight`, broader expression functions, additional codecs, and project persistence remain unavailable. The dummy-column implementation and all existing CORE gates passed exact-target host run [`50040509316`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50040509316) on CORE code SHA `e51c12690ff22097c6f68d4af017f84f8d46400c`. The next bounded C2 handoff remains Split Group; this operation is not implemented yet. No Android/JNI/device result is inferred.
