# CORE-0002: Dependency-free CSV/TSV codec for the v1 dataset bridge

- **Status:** accepted; implementation and Rust tests are present, hosted validation pending.
- **Date:** 2026-12-16 UTC.
- **Scope:** `stat-data` delimited-text parsing/serialization and `stat-ffi::Session::{dataset_open,dataset_save}` only. This is a minimum working codec for the C1 bridge, not completion of the broader C2 data phase.

## Decision

Implement UTF-8 CSV and TSV import/export in `stat-data` without a third-party parser. The parser supports an optional UTF-8 BOM, LF/CRLF/CR record separators, quoted fields, doubled-quote escaping, and newlines inside quoted fields. It rejects malformed quoting, invalid row widths, duplicate/empty column names, unsupported delimiters, and non-finite numeric columns rather than silently repairing data.

`dataset_open` accepts `csv` and `tsv` (case-insensitive). Its `options_json` must be a JSON object and currently permits only optional `has_header: boolean` (default `true`); unknown keys or wrong types return `E_INVALID_REQUEST`. Headerless input receives `column_1`, `column_2`, and so on. A successfully imported dataset receives a unique session-local `dataset-N` ID and a display name derived from the filename stem. File access errors map to `E_FILE_IO`; malformed UTF-8/content maps to `E_INVALID_REQUEST`. Other Charter-listed import codecs return `E_METHOD_NOT_IMPLEMENTED`, and unknown formats return `E_FILE_FORMAT_UNSUPPORTED`.

Column inference is intentionally conservative: case-insensitive `true`/`false` columns become Boolean; canonical integer columns become `i64`; other finite numeric columns become `f64`; mixed or non-numeric columns remain text. Numeric-looking identifiers with leading zeroes stay text. Empty unquoted fields are system-missing; quoted empty fields represent concrete empty strings. `dataset_save` writes UTF-8 CSV/TSV with CRLF record separators and returns a JSON object containing `dataset_id`, normalized `format`, `path`, `bytes_written`, and `revision`.

## Trade-offs and remaining work

CSV/TSV do not preserve column labels, measures, user-missing metadata, or Date/DateTime storage types. This codec does not claim a lossless project round-trip. Parquet, SPSS SAV/Zsav, Stata DTA, `.sforge`, samples, mutation/history, and atomic project persistence remain outstanding. No dependency was added, and repository license metadata was not changed.

## Validation plan

`stat-data` tests cover quoted delimiters/quotes/newlines, BOM, missing versus quoted-empty cells, leading-zero identifiers, integer/float/Boolean inference, headerless TSV, serializer round-trip, malformed quoting, inconsistent records, duplicate headers, non-finite numbers, empty input, and invalid delimiters. `stat-ffi` integration tests exercise the UniFFI `dataset_open` and `dataset_save` adapters, JSON response shapes, error codes, and temporary-file cleanup. Hosted `rustfmt`, Clippy, and workspace-test validation is required before treating this implementation as validated; Kotlin/JNI/Android checks remain separate gates.
