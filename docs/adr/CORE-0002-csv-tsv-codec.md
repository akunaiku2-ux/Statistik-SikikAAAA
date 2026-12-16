# CORE-0002: Dependency-free CSV/TSV codec for the v1 dataset bridge

- **Status:** accepted and implemented; exact-target host validation passed on CORE commit `3ff4fc1cbdb834242cde7f6d2a3f3c3c8a984b9d` in run `49836399563`.
- **Date:** 2026-12-16 UTC.
- **Scope:** `stat-data` delimited-text parsing/serialization and `stat-ffi::Session::{dataset_open,dataset_save}` only. This is a minimum working codec for the C1 bridge, not completion of the broader C2 data phase.

## Decision

Implement UTF-8 CSV and TSV import/export in `stat-data` without a third-party parser. The parser supports an optional UTF-8 BOM, LF/CRLF/CR record separators, quoted fields, doubled-quote escaping, and newlines inside quoted fields. It rejects malformed quoting, invalid row widths, duplicate/empty column names, unsupported delimiters, and non-finite numeric columns rather than silently repairing data.

`dataset_open` accepts `csv` and `tsv` (case-insensitive). Its `options_json` must be a JSON object and currently permits only optional `has_header: boolean` (default `true`); unknown keys or wrong types return `E_INVALID_REQUEST`. Headerless input receives `column_1`, `column_2`, and so on. A successfully imported dataset receives a unique session-local `dataset-N` ID and a display name derived from the filename stem. File access errors map to `E_FILE_IO`; malformed UTF-8/content maps to `E_INVALID_REQUEST`. Other Charter-listed import codecs return `E_METHOD_NOT_IMPLEMENTED`, and unknown formats return `E_FILE_FORMAT_UNSUPPORTED`.

Column inference is intentionally conservative: case-insensitive `true`/`false` columns become Boolean; canonical integer columns become `i64`; other finite numeric columns become `f64`; mixed or non-numeric columns remain text. Numeric-looking identifiers with leading zeroes stay text. Empty unquoted fields are system-missing; quoted empty fields represent concrete empty strings. `dataset_save` writes UTF-8 CSV/TSV with CRLF record separators and returns a JSON object containing `dataset_id`, normalized `format`, `path`, `bytes_written`, and `revision`.

## Trade-offs and remaining work

CSV/TSV do not preserve column labels, measures, user-missing metadata, or Date/DateTime storage types. This codec does not claim a lossless project round-trip. Parquet, SPSS SAV/Zsav, Stata DTA, `.sforge`, samples, mutation/history, and atomic project persistence remain outstanding. No dependency was added, and repository license metadata was not changed.

## Validation evidence

`stat-data` tests cover quoted delimiters/quotes/newlines, BOM, missing versus quoted-empty cells, leading-zero identifiers, integer/float/Boolean inference, headerless TSV, serializer round-trip, malformed quoting, inconsistent records, duplicate headers, non-finite numbers, empty input, and invalid delimiters. `stat-ffi` tests exercise the UniFFI `dataset_open` and `dataset_save` adapters, JSON response shapes, error codes, and temporary-file cleanup. Exact-target run [`49836399563`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/49836399563), dispatched with CORE input `3ff4fc1cbdb834242cde7f6d2a3f3c3c8a984b9d`, passed `core-integration` (rustfmt, Clippy, workspace tests), `core-contract`, and `core-oracle-ols`.

The first exact-target attempt, run `49835671864`, failed on formatting, Clippy's manual character comparison, and a stale test expecting CSV to remain unimplemented. The test was corrected to check the still-unsupported Parquet format; formatting and Clippy were fixed. Run `49836132370` then caught one remaining rustfmt line-wrap difference, fixed before the passing run. These failures were not hidden or turned into skipped tests. Exact codec evidence is host Rust run `49836399563`; it is not Android/JNI evidence. PLATFORM run `49836463149` later generated bindings and checked ARM64 16 KiB alignment on its PR tree, but the Kotlin gateway compile initially failed due to a PLATFORM-owned `BridgeError`/`BridgeException` mismatch. PLATFORM fixed it: runs `49838044142` and `49838993693` passed Kotlin generation/compile, JVM tests, ARM64 16 KiB, and native debug APK audit on PR trees; Issue #29 is closed. Those trees do not contain this codec commit. A separate Android check `49838994841` failed at its generic build/test step without retrievable diagnostic logs; no cause is attributed to CORE.
