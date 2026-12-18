# CORE-0009: Typed categorical dummy-column transform

- **Status:** implemented as a bounded `datasetApply` operation; not full transformation-language support.
- **Date:** 2026-12-16 UTC.
- **Scope:** `rust-core/stat-ffi` parsing/dispatch and `rust-core/stat-data::DatasetHistory` atomic append/history support. This delivers the Charter A.7.1 `make_dummies` operation; Split Group is a separate bounded operation specified in CORE-0010; Weight Cases is separately specified and validated under CORE-0012. C1/C2 remain incomplete.
- **Exact host evidence:** run [`50040509316`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50040509316) tested CORE code SHA `e51c12690ff22097c6f68d4af017f84f8d46400c` and passed `core-integration` (rustfmt, Clippy, workspace tests), `core-contract`, and `core-oracle-ols`. This is host-side evidence only; it is not JNI/device execution, current-branch native validation, or distribution-license approval.

## Decision

Implement one strict, typed operation that appends indicator columns for observed categories in a selected source column. Keep the source column and all stored rows unchanged. Build all output columns before the single atomic `AddColumns` history action; any invalid request, name collision, output-limit failure, or allocation/column validation error must leave dataset contents, metadata, history, and revision unchanged.

The accepted request shape is:

```json
{"op":"make_dummies","column":"group","prefix":"grp","drop_first":false,"include_missing":true}
```

Only `op`, `column`, `prefix`, `drop_first`, and `include_missing` are accepted. `column` is required and must name an existing column. `prefix` is optional and defaults to the source name; when supplied it must be a string that is not blank after trimming. `drop_first` and `include_missing` are optional booleans defaulting to `false`; other JSON types are rejected rather than coerced.

## Encoding rules

- Every storage type currently supported by `stat-data` is accepted: `f64`, `i64`, `str`, `bool`, `date`, and `datetime`. Observed values retain their storage type while category keys are deduplicated.
- System-missing cells and user-defined missing codes do not become observed categories. They are treated as missing for the optional indicator.
- Categories are sorted deterministically in the source type's natural ascending order: numeric order for `f64`/`i64`/date/datetime, lexical order for strings, and `false` before `true`. Finite `f64` signed zeros are normalized to one level before sorting/deduplication.
- For each retained category, append a `bool`/Nominal column named `<prefix>_level_<sorted-level-number>`; numbering starts at one and is based on the full sorted observed-level list, even when the first level is dropped. The column label is `<source-name> = <typed-value-debug-representation>`.
- `drop_first:true` omits the lowest observed category as the reference level. It has no effect when there are no observed categories.
- `include_missing:true` appends `<prefix>_missing`, with `true` for both system-missing and user-missing source cells and `false` otherwise; its label is `<source-name> = missing`.
- Generated values themselves are non-missing booleans and carry no user-missing codes. Existing columns and row order are preserved; generated columns append at the end as one undoable action and redo restores the same columns.
- A request that would emit zero columns is rejected. At most 256 observed levels and 256 output columns are allowed; exceeding either bound rejects the operation atomically. Duplicate output names (including collisions with existing columns) are also rejected atomically.

## Alternatives and boundary

- **First-seen category ordering:** rejected because it makes column order depend on incidental row order. Deterministic typed ordering makes the generated names stable for the same data values.
- **Coerce categories to strings or numbers:** rejected because it can merge distinct typed values and silently lose precision. Matching and ordering stay within the source storage type.
- **Treat user-missing codes as ordinary levels:** rejected because the dataset model already distinguishes those codes as missing for statistical use. The optional missing indicator combines them with system-missing.
- **Generate columns incrementally:** rejected because a collision/limit failure could otherwise leave a partial transform. The operation uses the atomic multi-column history patch.
- **Infer weights/split groups or rewrite the source:** explicitly out of scope. Split Group and Weight Cases are separate operations; their contracts are specified in CORE-0010 and CORE-0012, respectively. No statistical-method support is inferred from dummy generation.

## Validation and contract handoff

Regression tests cover all six storage types, deterministic ordering, system/user missing handling, labels and metadata, first-level dropping, the missing indicator, one-step undo/redo, redo-branch truncation, invalid shapes, collisions, level/output limits, atomic failure, and the fixture contract. The fixture records `make_dummies` as supported at revision 12 and includes seven-column metadata/value assertions.

The CORE-owned APP handoff is `docs/requests/from-core/20261216-to-app-dataset-operation-contract.md`. Its current support list reflects this implementation. Split Group is implemented as a separate bounded C2 step in CORE-0010; Weight Cases is implemented separately under CORE-0012 and is not part of this dummy-generation ADR.
