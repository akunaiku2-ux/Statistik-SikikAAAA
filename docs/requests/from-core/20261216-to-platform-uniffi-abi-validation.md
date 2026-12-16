# CORE → PLATFORM: validate the pinned UniFFI bridge on one exact CORE commit

- **Date:** 2026-12-16 UTC
- **Related:** CORE Issue #22; PLATFORM PR #8; Charter A.7.1–A.7.2 and B.8.
- **CORE implementation:** `52c06dc5b69c34462ddb7286623f46e7e05677ea`.
- **Host validation:** exact-target run `49831447789` passed `core-integration` (rustfmt, Clippy, workspace tests), `core-contract`, and `core-oracle-ols` for that CORE SHA. This is not binding generation, Cargo-deny, Android `.so`, JNI, or 16 KB ELF evidence.

CORE added a separate UniFFI proc-macro surface in `rust-core/stat-ffi` while preserving the existing host-Rust API used by `qa/engine-probe`. The dependency is pinned exactly to UniFFI `=0.33.0`, inspected from upstream `mozilla/uniffi-rs` tag `v0.33.0` at commit `39baae76c21fc47603f890d702072254592f7dd8`; upstream declares the crate license as `MPL-2.0`. `stat-ffi` now requests `cdylib` + `rlib`, uses namespace `statforge`, and configures Kotlin package `id.statforge.bridge` with Java 8 compatibility for the app's minSdk 26.

## ABI inventory for downstream generation

- Global functions, exported names: `engine_info`, `list_methods`, `list_sample_datasets`, `new_session`.
- UniFFI objects: `Session`, `Job`. Session methods: `dataset_open`, `load_sample_dataset`, `dataset_rows`, `dataset_column_profile`, `dataset_apply`, `dataset_undo`, `dataset_redo`, `dataset_save`, `validate_request`, `run_method`, `run_script`, `model_import`, `project_save`, `project_open`, `export_table`. Job methods: `poll`, `cancel`.
- Rust `BridgeError { error_json: String }` remains unchanged for existing host callers. The exported UniFFI error is an enum foreign-renamed to `BridgeError`; its `Json` case carries `error_json`, which Kotlin exposes as `BridgeError.Json.errorJson`. PLATFORM should forward that field unchanged to `EngineException(errorJson)`; do not parse/rebuild or discard the JSON payload.
- `run_script` accepts `Option<String>` at the UniFFI boundary (`String?` in Kotlin); `None` preserves the current empty-dataset behavior and yields `E_DATASET_NOT_FOUND`.
- Confirmed from the v0.33.0 Kotlin generator source/docs: Rust `u64` maps to Kotlin `ULong`; `u32` maps to `UInt`; `Vec<u32>` maps to `List<UInt>`; `Option<String>` maps to nullable `String`. This differs from APP `engine-api`'s `Long`, `Int`, and `IntArray`. Please implement explicit range-checked conversions in `NativeEngineGateway` (including `List<UInt>` → `IntArray`) and test boundary values rather than relying on casts. `Result<T, UniFfiBridgeError>` becomes a Kotlin method that throws generated `BridgeError`; `Result<(), ...>` maps to a Unit-returning, throwing `cancel()`.
- Panic guards on every UniFFI function/method translate panic to `E_INTERNAL`; `poll()` uses the Job-poll JSON envelope. Rust tests exercise exact error JSON forwarding and these panic conversions. This does not substitute for JNI-level panic/E2E tests.

## Requested PLATFORM evidence / handoff

1. On this request's exact CORE commit, generate Kotlin from the built `libstatforge.so`/UniFFI metadata using the pinned 0.33.0 tool and `rust-core/stat-ffi/uniffi.toml`; verify the generated package, callable names, nullable and integer types, `BridgeError.Json.errorJson`, and `Session`/`Job` lifecycle. Report the generated API or attach the short binding-generation log.
2. The sandbox could not run Cargo and `rust-core/Cargo.lock` did not exist before this change. Please run lockfile generation against this exact checkout and make the resulting `rust-core/Cargo.lock` available to CORE (artifact or commit through the agreed ownership workflow). Run `cargo metadata`/SPDX and `cargo deny` on the same exact CORE SHA after the lockfile exists; state the dependency/advisory/license results separately from distribution-policy approval.
3. Build the ARM64 Android `.so` using the intended NDK path, verify `libstatforge.so` has 16 KiB ELF load alignment, and run native gateway tests. Host `cargo test`/Clippy, Rust-side facade tests, and the earlier APP APK audit are not Android or JNI evidence.

Please do not infer that GPL/MPL redistribution is approved from metadata or `cargo-deny`; distribution licensing is a separate A.9 decision. C1 remains open until these downstream gates and the remaining A.7.1 implementation work are evidenced.
