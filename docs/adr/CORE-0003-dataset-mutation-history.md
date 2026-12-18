# CORE-0003: Atomic dataset mutation subset and reversible history

- **Status:** accepted for the bounded dataset-operation subset. Exact-target host run [`50040509316`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50040509316) on CORE code SHA `e51c12690ff22097c6f68d4af017f84f8d46400c` passed rustfmt, Clippy, workspace tests, contract, and OLS oracle, including the typed case-filter and `make_dummies` increments. Native prerequisites [`50037342298`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50037342298) remain pre-rebase evidence with license caveats; Android E2E run [`50028917279`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50028917279) stopped at the KVM gate before emulator tests. These bounded operations do not complete C1/C2 or establish JNI/device support.
- **Date:** 2026-12-16 UTC.
- **Scope:** Rust-owned `stat-data::DatasetHistory` and `stat-ffi::Session::{dataset_info,dataset_apply,dataset_undo,dataset_redo}`. Stable single-key sorting, bounded numeric `compute` (including fixed-offset raw-order `lag(expr[, k])` and first-difference `diff(expr)`), typed append-only `recode`, single-predicate and bounded compound case filters, typed `make_dummies`, Split Group, and Weight Cases are narrow C2 increments; none completes C1 or the broader C2 transformation engine.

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
{"op":"filter","column":"score","comparison":"gt","value":2.5}
{"op":"filter_group","logic":"and","conditions":[{"column":"score","comparison":"gte","value":2.5},{"column":"group","comparison":"eq","value":"A"}]}
{"op":"filter","clear":true}
{"op":"compute","new_column":"log_income","expression":"ln(income)"}
{"op":"recode","column":"group","new_column":"group_code","target_type":"i64","rules":[{"from":"Control","to":0},{"from":"Treatment","to":1}],"otherwise":"missing"}
{"op":"make_dummies","column":"group","prefix":"grp","drop_first":false,"include_missing":true}
```

- `set_measure.measure` is exactly `nominal`, `ordinal`, or `scale`.
- `set_value_labels.labels` is an object from string keys to string labels.
- `set_user_missing.values` is a JSON array with values matching the column storage type; `null` is not a user-missing code. An empty array clears the codes.
- `edit_cell.value` must match the column storage type. `null` means system missing. There is no implicit conversion. `f64` accepts only finite JSON numbers; `i64`, `date` (integer days from Unix epoch), and `datetime` (integer milliseconds from Unix epoch) require integer JSON numbers with range checks; `str` and `bool` require JSON strings and booleans, respectively.
- `rename.new_name` must not be blank and must not duplicate another column name. `drop_column` preserves the removed column in history so undo restores its prior index and metadata.
- `sort.direction` is exactly `asc` or `desc`. Sorting is by one existing column; `f64`, `i64`, text, bool, date, and datetime values use their storage-type order without coercion. System-missing and user-missing rows sort last in either direction. Equal keys (including missing rows) retain their prior row order, and every column remains row-aligned. The inverse row permutation is stored in bounded history for undo/redo.
- `filter` accepts one typed comparison over one existing column (`eq`, `ne`, `lt`, `lte`, `gt`, `gte`, `is_missing`, or `is_not_missing`) or the exact `{"op":"filter","clear":true}` request. The additive `filter_group` applies 2–16 flat typed predicates with one `and` or `or` connector and no nested expressions. Missing comparisons accept no value; the other comparisons require a value of the exact storage type. System/user-missing cells match `is_missing`, fail `is_not_missing`, and never match other comparisons. A new filter replaces the single active selection mask; cell/metadata edits do not recompute it, and users reapply the filter to refresh. Stored rows, their indices, row windows, profiles, and CSV/TSV saves remain raw; `DatasetInfo.filter_active` exposes only whether a mask is active. `run_method` and read-only `run_script` analyze a selected-row snapshot; sort moves the mask with rows. Applying, clearing, undoing, and redoing filters use one bounded history entry each. Full details are in `docs/adr/CORE-0008-typed-case-filter.md`.
- `recode` is append-only: it maps typed `from` values to typed `to` values in a new column with an explicit `target_type`. It accepts 1–256 unique rules; `to: null` makes that value system-missing, while `from: null` is rejected and source system-missing always stays system-missing. `otherwise` is required: `missing` turns unmapped observed values into system-missing, and `keep` copies them only when source and target types match. With `keep`, unmapped user-missing codes and their missing metadata are retained. An explicit rule for a user-missing code converts it to the requested ordinary value (or system-missing for `to: null`). No labels or measurement level are inferred; the new column receives the storage type's normal default measure. Undo/redo removes/restores the appended column as one history action. The rule grammar and limits are specified in CORE-0007.
- `make_dummies` is a strict typed transform over one source column. It excludes system/user-missing values from observed levels, sorts levels deterministically in source-type order, optionally drops the first level and/or appends one missing-indicator column, and atomically appends all generated Bool/Nominal columns as one history action. The exact request grammar, ordering, missingness, naming, and 256-level/output limits are specified in CORE-0009.
- Unknown fields in a supported operation are `E_INVALID_REQUEST`. The bounded numeric `compute` subset is specified in CORE-0006. `split` configures up to eight reversible split columns and adds grouped output for implemented summary/OLS and read-only script analyses; its typed grouping, filtering, missing-value, cancellation, limit, and atomic-result rules are specified in CORE-0010. `weight` follows the accepted frequency-weight contract in CORE-0012; methods without tested weight behavior remain `E_METHOD_NOT_IMPLEMENTED`. An unknown operation name is `E_INVALID_REQUEST`.

## Revision, undo, and redo

- Imported/registered datasets start at revision 0.
- Each successful `dataset_apply`, `dataset_undo`, or `dataset_redo` advances the current revision by one; historical revisions are never restored or reused.
- A failed validation, unsupported operation, clear request with no active filter, empty undo/redo stack, or exhausted revision counter does not advance the revision.
- A new successful mutation after undo clears the redo stack. `DatasetInfo.can_undo` and `can_redo` reflect the actual stacks.
- History retains at most 32 reversible operations per dataset. When the bound is exceeded, the oldest undoable action is discarded; the current dataset is not discarded.
- Operations update state atomically: validation is completed before mutation, and a failed operation leaves the data and revision unchanged. A process-level allocation failure cannot be recovered from by this in-memory facade.

## Rationale and limits

A small reversible history allows the v1 session API to support metadata, cell-edit, rename, drop, stable row-sort, single-predicate and bounded compound case filters, split-column configuration, and append-only derived-column operations without pretending that the full transform language exists. Patch-based history avoids cloning every dataset for ordinary edits; dropping a column retains only that removed column for undo, sort retains a row permutation rather than cloning column data, filter retains only its selected-row mask, and split configuration retains only the prior column-index vector. Compute and recode reuse the atomic append-column patch; `make_dummies` uses the atomic multi-column patch. The history bound limits retained deltas. Row creation/deletion and broader/vectorized expression evaluation need separate semantics and tests; the bounded compute, recode, filter, dummy-generation, Split Group, and Weight Cases subsets are specified in CORE-0006, CORE-0007, CORE-0008, CORE-0009, CORE-0010, and CORE-0012.

This ADR deliberately does **not** claim full support for the broader transform language, Parquet/SAV/DTA, sample data, or project persistence. The bounded numeric-expression `compute` (including fixed-offset `lag`, first-difference `diff`, and sample-standardized `zscore`), typed append-only `recode`, single-predicate and bounded compound `filter`/`filter_group`, typed `make_dummies`, Split Group, and Weight Cases subsets are implemented; their grammars and limits are specified separately in `docs/adr/CORE-0006-safe-numeric-compute.md`, `docs/adr/CORE-0007-typed-recode.md`, `docs/adr/CORE-0008-typed-case-filter.md`, `docs/adr/CORE-0009-typed-dummy-columns.md`, `docs/adr/CORE-0010-split-group.md`, `docs/adr/CORE-0012-frequency-weights.md`, and `docs/adr/CORE-0014-bounded-lag-offsets.md`. These narrow subsets do not imply full transformation coverage, a `dummy()` compute function, or full C2 support.

The current `validate_request` fix allowlist is empty: every emitted `ValidationIssue.fix` is `null`, and `error_json.suggested_actions` is an empty array. Charter A.7.5 examples are not currently enabled action IDs. No arbitrary fix payload is accepted or executed. A future non-null fix must name an explicitly allowlisted action, define an exact payload schema, and state whether it maps to an undoable `datasetApply` operation or a request-only option change.

## Validation

Exact-target hosted run [`50220431116`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50220431116) tested CORE SHA `0c9f0a2e18e699a66dabb8b2332a2a8ced97870d` and passed `core-integration`, `core-contract`, and `core-oracle-ols`, including strict compound filtering and reversible selection-mask history. APP jobs and the optional polynomial diagnostic were skipped; no JNI/device result is inferred.

Exact-target hosted run [`50051115782`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50051115782) tested CORE code SHA `c6f53ba7d26c16c4af7276586c4bf96fdba20705` and passed `core-integration` (rustfmt, Clippy, workspace tests), `core-contract`, and `core-oracle-ols`, including Split Group strict parsing/history, grouped summary/OLS/script, filters, cancellation, group limits, and all-or-nothing errors. Earlier exact-target run [`50040509316`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50040509316) against CORE SHA `e51c12690ff22097c6f68d4af017f84f8d46400c` validates the `make_dummies` parser, atomic AddColumns history, fixture revision 12/seven-column metadata and values, plus prior filter, sort/history, compute, recode, samples/templates, and profile/export regressions. Earlier exact-target runs [`50034156901`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50034156901) and [`50028682320`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50028682320) validate preceding filter and pre-filter code; [`50024244117`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50024244117), [`50002132004`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50002132004), and [`49998998559`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/49998998559) validate recode, compute, and sort/history increments. No Kotlin, JNI, or device execution is inferred.
