# CORE-0016: Strict Parquet dataset I/O prerequisite contract

- **Status:** prerequisite contract defined; Parquet reader/writer and codec dependency are not implemented or selected.
- **Date:** 2026-12-16 UTC.
- **Scope:** a future standalone `dataset_open`/`dataset_save` Parquet subset. This does not add Parquet-backed `.sforge`, SAV/ZSAV, or DTA support, and does not complete C1/C2.
- **Related decisions:** CORE-0002 (CSV/TSV), CORE-0003 (dataset history), CORE-0013 (`.sforge` and model I/O).

## Decision

Do not expose Parquet as supported until the storage-boundary semantics below have direct tests against real Parquet fixtures and the selected dependency graph has passed license and Android-target checks. CSV/TSV remain dependency-free and unchanged. This ADR defines the candidate contract and acceptance gate; it does not add a Parquet crate, alter the lockfile, or claim codec compatibility.

### Values and missingness

- A Parquet null validity bit maps to system-missing `None`.
- A valid empty UTF-8 value maps to `Some(String::new())`; it is not null.
- A user-missing sentinel remains a concrete, valid typed cell value. The list of such sentinels is column metadata, not a second null encoding. A file without StatForge metadata therefore has no user-missing sentinels unless a later explicit standard mapping is adopted.
- Non-finite floating values are rejected as invalid dataset values; they are never silently converted to null.
- `DatasetInfo.n_missing` continues to count system- and user-missing values together, while row windows retain the user-missing flags separately.

The new `stat-data` regression `storage_prerequisite_keeps_system_missing_user_missing_and_empty_text_distinct` pins those in-memory distinctions, including the label, measure, value-label, and user-missing metadata that a future codec must preserve.

### Schema subset

Use the Parquet/Arrow schema, not value inference, and accept only an exact, lossless mapping to the six current storage types:

| CORE type | Candidate Arrow type |
|---|---|
| `F64` | `Float64` (finite values only) |
| `I64` | `Int64` |
| `Str` | `Utf8` |
| `Bool` | `Boolean` |
| `Date` | `Date32` (days from Unix epoch) |
| `DateTime` | `Timestamp(Millisecond, no timezone)` |

No implicit narrowing, widening, string parsing, timezone conversion, or precision loss is allowed. Nested, decimal, binary, unsupported timestamp units/timezones, and other unmappable logical types fail explicitly. Page-level dictionary encoding is a Parquet encoding, not a column type: a reader may accept it only when it decodes to one of the exact scalar types above; an Arrow `Dictionary` array is not accepted as an internal column type. Preserve field order and names; duplicate/blank names and inconsistent row lengths fail before session registration. The exact Arrow APIs and logical-type behavior still need verification in the chosen version.

### StatForge metadata mapping

The candidate file-level Parquet key is `statforge.dataset.v1`, whose JSON value contains `version: 1`, `dataset_name`, and one ordered `columns` entry per Parquet field. Each column entry contains `name`, nullable `label`, `measure`, `value_labels`, and typed `user_missing` values. The entry's name and position must match the physical schema. Metadata values are validated against the exact field type; unknown fields, malformed values, a mismatched schema, and unknown `statforge.dataset.*` versions fail closed before the dataset is registered.

For ordinary third-party Parquet without this key, use the filename stem for the dataset name, no label/value labels/user-missing values, and the same default measure as `Column::new` for the mapped data type. Other vendors' custom metadata is not represented by the current `Column` model and is not claimed to round-trip. A future adapter test must verify that the selected writer/reader preserves this key and its exact JSON payload.

The metadata envelope is a proposed wire contract until exercised through the actual Parquet reader and writer; do not report it as a supported public format before those tests pass.

### Compression and I/O behavior

The initial candidate subset is uncompressed Parquet only: write `UNCOMPRESSED`; inspect every row-group column chunk on read and reject a file if any chunk uses another codec. Do not depend on a library's default feature bundle. Add another codec only in a separately tested increment after dependency licensing, Android compilation, read/write fixtures, and feature-size implications have been checked.

Decode and validate the complete schema, values, metadata, and compression policy into a local `Dataset` before allocating a session ID or registering it; any failure must leave session state and ID allocation unchanged. Save must retain the existing same-directory temporary-file, sync, and atomic-rename behavior. A standalone Parquet file stores the raw ordered columns and supported column metadata only: the session dataset ID/revision, undo history, active filter, split configuration, and selected weight configuration are not portable in this subset. `.sforge` remains separate and continues to have no Parquet payload.

## Dependency and platform evidence

Arrow Rust tag `60.2.0` resolves to commit `5d46410e46b2f5c09fc5dbdef856efcc28541c85`. Its workspace manifest declares Apache-2.0, Rust 1.88, and edition 2024; the Parquet crate's default feature set enables Arrow plus Snappy, Brotli, Flate, LZ4, Zstd, base64, and SIMD UTF-8. Its `arrow` feature with default features disabled is a candidate to avoid those optional codec features, but it still brings the Arrow integration and non-optional Parquet dependencies. This is source-manifest evidence only: no dependency has been selected, resolved into this workspace lockfile, license-audited, or built for `aarch64-linux-android`. The repository's existing source-license review is incomplete, and this note does not authorize distribution.

Sources: [Arrow Rust 60.2.0 workspace manifest](https://github.com/apache/arrow-rs/blob/60.2.0/Cargo.toml), [Parquet 60.2.0 manifest](https://github.com/apache/arrow-rs/blob/60.2.0/parquet/Cargo.toml).

## Required tests before enabling the format

- Nulls, valid empty strings, concrete user-missing sentinels, finite/non-finite floats, and aggregate missing counts remain distinct.
- Round-trip all six mapped types, ordered fields, labels, measures, value labels, user-missing sentinels, all-null columns, and multiple row groups.
- Files without StatForge metadata receive the documented defaults; malformed, unknown-version, type-mismatched, and schema-mismatched metadata fail without session mutation.
- A genuinely compressed fixture (including a mixed-codec/multi-row-group case) is rejected by the uncompressed-only build before registration; writer output is inspected to prove it is uncompressed.
- Unsupported logical types, invalid UTF-8, out-of-range values, oversized inputs, and output failures fail without mutating an existing dataset or damaging an existing destination.
- Exact-target `core-integration`, `core-contract`, and `core-oracle-ols`, Cargo license checks, and the ARM64 16-KiB-aligned native build pass for the pinned dependency graph. Host/build evidence does not imply JNI/device execution.

## Validation status

The in-memory semantic regression is added in this prerequisite increment. Local Cargo/Rust tools are unavailable. Exact-target run [`50228528365`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50228528365) targeted source SHA `20732105302bb4ef69ee1fb0b06890f6d84e78d0` and failed `core-integration` with rustfmt layout differences in the new test; those were corrected in commit `d647bd17b58095db2aafc79c9f09779fb950ddf3`. A follow-up exact-target dispatch for that full SHA was blocked before run creation by GitHub API rate limiting (HTTP 403), so hosted validation of the fix is pending. No Parquet parser/writer, codec fixture, dependency, or Parquet support claim exists yet.
