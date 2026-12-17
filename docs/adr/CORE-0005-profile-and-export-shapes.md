# CORE-0005 — Stabilize column-profile and table-export JSON shapes

- **Status:** accepted for the A.7.1 Rust facade; this clarifies existing behavior and does not amend contract v1.
- **Date:** 2026-12-16 (UTC).
- **Scope:** `Session::dataset_column_profile` and `Session::export_table` JSON responses, plus a golden fixture and Rust contract tests.
- **Related:** APP request `docs/requests/from-app/20261216T122500Z-to-core-profile-export-shapes.md`.

## Decision

Keep `dataset_column_profile(dataset_id, col)` returning one JSON object with `dataset_id`, `column`, `missing_count`, `n_unique`, `stats`, and `sparkline_bins`:

- `missing_count` and `stats.missing` count system-missing cells and user-defined missing codes. `n_unique` counts distinct observed values after excluding both forms of missing.
- For numeric columns with at least one observed value, `stats` is an object with `n`, `missing`, `mean`, `sample_std_dev`, `standard_error_mean`, `min`, `q1`, `median`, `q3`, `max`, and `iqr`. Counts are JSON integers; finite estimates are JSON numbers; undefined sample standard deviation/standard error use JSON `null`. If the column is nonnumeric or has no observed numeric value, `stats` is `null`.
- `sparkline_bins` always contains eight nonnegative integer counts. Numeric observed values are distributed across eight equal-width bins over their observed range; missing and user-missing values are excluded. Constant-valued numeric data use the central bin (index 3). Nonnumeric or all-missing data return eight zeroes.

Keep `export_table(table_json, format)` returning a JSON envelope `{"format":"<normalized-format>","content":"<UTF-8 text>"}`. The supported normalized formats remain `csv`, `html`, and `latex_booktabs`. CSV is UTF-8 without a BOM, uses LF record separators and CSV double-quote escaping, and ends with LF. HTML escapes text content and emits a compact table fragment. LaTeX emits a `booktabs` tabular fragment with alignment derived from each column's `align` (`right` → `r`, `center` → `c`, otherwise `l`) and escapes TeX-special characters. A malformed table shape returns `E_INVALID_REQUEST`; an unsupported format returns `E_FILE_FORMAT_UNSUPPORTED`; errors retain the standard v1 JSON envelope.

The golden fixture `rust-core/stat-ffi/tests/fixtures/profile-export-v1.json` pins these shapes, missing-value rules, Unicode preservation, delimiters/newlines, escaping, and failure codes. Rust tests compare the real facade output to that fixture. These clarifications do not change APP-owned code or imply an Android/JNI test.

## Verification and remaining scope

The fixture and exact-output Rust regression test passed on exact-target run [`49945190719`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/49945190719) for CORE code SHA `397f9bfb052d7c9ab7f4c247b74365e199d5f16c`. `core-integration` (rustfmt, Clippy, workspace tests), `core-contract`, and `core-oracle-ols` passed. The workspace regression compares real facade responses to the golden profile/export fixture, including missingness, numeric stats/null and bin shapes, Unicode, escaping, LF endings, and failure codes. APP jobs were skipped for target `core`; this is not an Android/JNI test. The remaining A.7.1 API gaps and C1/C2 completion remain separate and open.
