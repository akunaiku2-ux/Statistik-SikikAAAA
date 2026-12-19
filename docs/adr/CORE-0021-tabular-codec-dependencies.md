# ADR CORE-0021 — Dependencies for Parquet and XLSX codecs

- **Date:** 2026-12-19 (UTC)
- **Status:** accepted
- **Owner:** CORE

## Context

C-004 requires typed CSV, TSV, Parquet, and XLSX I/O. The existing handwritten
CSV/TSV codec is dependency-free and already host-tested. Implementing Parquet
or Office Open XML containers by hand would duplicate mature format machinery
and create an avoidable interoperability and security burden. Charter A.9
requires each new version and license to be checked against a primary source
before adoption, and requires all code linked into the APK to use a permitted
license.

The dependency check used release tags and manifests from the upstream GitHub
repositories on 2026-12-19. A release version is a candidate until Cargo has
resolved it into `rust-core/Cargo.lock` and hosted CI has compiled and audited
the exact graph.

## Decision

1. Use `parquet2` **0.17.1** directly with default features disabled and only
   its Pure Rust Snappy feature enabled. The adapter is deliberately flat and
   narrow: optional primitive columns, plain pages, Snappy output, UTF-8 byte
   arrays, and standard string/date/millisecond-timestamp logical annotations.
   It preserves all six StatForge storage types and row count in standard
   key-value metadata, rejects nested or unsupported encodings explicitly, and
   does not copy the upstream test-only array abstraction. Apache Arrow Rust
   60.2.0 and arrow2 0.17.0 both failed mandatory hosted gates described below.
2. Use `calamine` **0.40.0** for XLSX import with default features disabled.
   Upstream release `v0.40.0` was published 2026-12-07. Its manifest declares
   MIT, Pure Rust spreadsheet reading, edition 2021, and MSRV 1.89. Image
   extraction stays disabled.
3. Use `rust_xlsxwriter` **0.106.0** for XLSX export with default features
   disabled. Upstream tag `v0.106.0` declares MIT OR Apache-2.0, edition 2021,
   and MSRV 1.88. Its default feature set is empty and uses the Rust deflate
   path; Polars, Serde derive, JavaScript/Wasm, enhanced autofit, and native
   zlib stay disabled.
4. Preserve StatForge types rather than exposing Arrow or spreadsheet types.
   Parquet logical date and timestamp columns map to `Date` days and
   `DateTime` milliseconds relative to the Unix epoch. XLSX dates use the
   cell's date formatting and are normalized to the same representation.
   Blank/null cells remain system missing. User-missing metadata is not a
   standard Parquet/XLSX property and is not silently synthesized.
5. Keep CSV/TSV behavior unchanged. `dataset_open` and `dataset_save` dispatch
   the new codecs through `stat-data`; errors continue to cross A.7 as
   structured `BridgeError` JSON. Writes retain the existing atomic replacement
   rule so a failed encode never truncates a destination.

## Verification gates

Acceptance requires all of the following on one immutable source commit:

- lockfile resolution records the exact selected direct versions;
- `cargo-deny` accepts the complete transitive graph and no forbidden native or
  copyleft dependency is linked into the APK;
- rustfmt, Clippy with warnings denied, workspace tests, and codec regression
  tests pass on hosted Rust;
- the Android ARM64 build compiles the same locked graph;
- Parquet and XLSX tests cover every StatForge storage type, system missing,
  dates around the Unix epoch, non-ASCII strings, malformed input, unsupported
  spreadsheet values, atomic replacement, and import/export round trips.

The exact accepted lock graph and final implementation passed hosted Rust run
`50469381807`, Android run `50469381820`, compile-test run `50469381816`, and
native-prerequisites run `50469381815`. The Rust gate reconciled 105 Cargo
archives with zero unverified archives and passed `cargo-deny`. These checks
establish source, build, and test evidence; they are not by themselves final
distribution approval.

## Alternatives rejected

- **Handwritten Parquet and XLSX implementations:** rejected because both
  formats require substantial container, schema, encoding, and compatibility
  machinery unrelated to statistical semantics.
- **Polars as the common codec layer:** rejected for C-004 because the selected
  narrow crates avoid linking an entire dataframe engine only to translate
  six StatForge storage types.
- **Apache Arrow Rust 60.2.0:** initially selected with narrow features, then
  rejected by the first hosted dependency audit. Its all-target lock graph
  includes `const-random-macro → tiny-keccak` under Arrow's wasm `ahash` path;
  `tiny-keccak` is CC0-1.0, which the repository allow-list does not authorize.
  Run `50457972203` is the evidence; CORE did not relax `deny.toml`.
- **arrow2 0.17.0:** rejected after its implementation compiled and its
  round-trip tests ran: `cargo-deny` reported RUSTSEC-2025-0038, an out-of-bounds
  safe API in the unmaintained crate. Run `50458322623` is the evidence. No
  advisory ignore was added.
- **Default codec features:** rejected because they enable codecs and subsystems
  that this product path does not require, increasing binary size and
  license/audit surface.
- **A single XLSX crate for both directions:** no selected crate provides both
  the mature typed reader needed here and the bounded writer API under the
  same verified feature set. Using the focused reader and writer keeps each
  responsibility explicit.

## Sources checked

- arrow2 tag `v0.17.0`, `Cargo.toml`, Parquet examples, and Apache license:
  <https://github.com/jorgecarleitao/arrow2/tree/v0.17.0>
- parquet2 tag `v0.17.1`, `Cargo.toml`, and Apache license:
  <https://github.com/jorgecarleitao/parquet2/tree/v0.17.1>
- Calamine release `v0.40.0`, `Cargo.toml`, and `LICENSE-MIT.md`:
  <https://github.com/tafia/calamine/releases/tag/v0.40.0>
- rust_xlsxwriter tag `v0.106.0`, `Cargo.toml`, `LICENSE_MIT.md`, and
  `LICENSE_Apache2.0`:
  <https://github.com/jmcnamara/rust_xlsxwriter/tree/v0.106.0>
