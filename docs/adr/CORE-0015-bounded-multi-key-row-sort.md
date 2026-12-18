# CORE-0015: Bounded lexicographic multi-key row sorting

- **Status:** implemented; exact-target host validation passed.
- **Date:** 2026-12-16 UTC.
- **Scope:** additive `dataset_apply` operation `sort_by`, `stat-data::DatasetHistory`, and the shared dataset-operation fixture. Existing single-column `sort` stays unchanged. This is a narrow C2 data-manipulation increment, not completion of C1/C2 or the broader import/export surface.
- **Related decisions:** CORE-0003 dataset mutation history, CORE-0008 typed case filters, and CORE-0012 frequency weights.

## Decision

Add a separate strict operation rather than changing the established single-column `sort` JSON shape:

```json
{"op":"sort_by","keys":[{"column":"region","direction":"asc"},{"column":"score","direction":"desc"}]}
```

`keys` must contain 2–8 entries. Each entry accepts exactly `column` and `direction`; `column` must be a non-blank existing column name and may appear only once. `direction` is exactly `asc` or `desc`. No key expressions, aliases, implicit conversions, unknown fields, or nested forms are accepted. Invalid requests fail before data, filter state, history, or revision changes.

Sorting is lexicographic in request order. Each key compares values in the stored column type's native order: finite `f64`, `i64`, string, boolean, date, or datetime. System-missing and user-missing values both sort after observed values at each key position, regardless of that key's direction. Two missing values tie for that key and comparison proceeds to the next key. Rows equal on all requested keys keep their original relative order, implemented as a final original-row-index tie-break.

A successful request computes one row permutation, applies it to every column and the active selection mask, and records the inverse permutation as one bounded undo/redo history action. Column metadata, split-column configuration, and the selected weight-column index are unchanged; weight values travel with their rows because the weight column is permuted with all other columns. Undo and redo use the existing monotonic revision behavior. The existing single-key `sort` remains source- and behavior-compatible.

## Alternatives considered

- **Change `sort` to accept either `column`/`direction` or `keys`:** rejected to avoid changing the accepted grammar of an existing operation. A separate additive `sort_by` has an unambiguous schema.
- **Accept one key through `sort_by`:** rejected because the established `sort` already covers that case; `sort_by` is intentionally a compound-key operation.
- **Sort missing values according to ascending/descending direction:** rejected. Missing-last at every key gives consistent missing placement and is independent of value direction.
- **Clone the dataset into history:** rejected. The established reversible permutation patch retains only row-index state rather than duplicating the full dataset.

## Regression coverage

`stat-data` tests cover per-key directions, lexicographic ties, system/user-missing ordering, stable equal-key rows, all-column and frequency-weight alignment, selected-mask alignment, maximum key count, duplicate/unknown columns, atomic errors, and undo/redo. A fixed-seed `proptest` regression (`128` cases, seed `20261216`) additionally generates primary/secondary keys with system-missing and user-missing values, compares the resulting row-id order with an independent lexicographic expectation, and checks column/filter/weight alignment, unchanged split/weight configuration, and undo/redo. `stat-ffi` tests cover strict JSON shape and field rejection, the 2/8 count bounds, duplicate/unknown/blank columns, direction validation, successful ordering, nonmutation on invalid input, and history round trips. The shared operation fixture pins the operation at revision 7 and its final revision advances to 22.

## Validation

Local Cargo/Rust tools are unavailable in this sandbox. Pinned Tree-sitter parsing, `git diff --check`, TOML parsing, and a manifest/lockfile consistency check passed locally. Exact-target hosted run [`50226302053`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50226302053) tested code SHA `95c071596479a0d377dbba5e58b31fd8ace95c4a`; `core-integration` (rustfmt, Clippy, workspace tests), `core-contract`, and `core-oracle-ols` all passed, including the fixed-seed property regression. APP jobs and the optional polynomial diagnostic were skipped. This is host evidence only and does not imply JNI/device execution or full C1/C2 support.
