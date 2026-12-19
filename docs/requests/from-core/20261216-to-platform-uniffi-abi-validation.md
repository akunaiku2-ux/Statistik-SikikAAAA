# CORE → PLATFORM: validate the pinned UniFFI bridge on one exact CORE commit

- **Date:** 2026-12-16 UTC
- **Related:** CORE Issue #22; PLATFORM PR #8; Charter A.7.1–A.7.2 and B.8.
- **Initial bridge implementation:** `35a65971dcb0a08122dd50dcdc7f4c0e3b968206`.
- **Latest exact source used for this ABI digest:** `6324c3d3a0b1b9060f9fb32b039a425b81bdb72b`; Rust run [`50454079568`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50454079568) passed rustfmt, Clippy with warnings denied, all workspace tests, NIST checks, and `cargo-deny`. Android run [`50454079573`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50454079573) also passed, but neither result is JNI/device execution: `native-engine` was skipped. The unrelated `schema` check failed for the catalog-count mismatch tracked in Issue #239.
- **Lockfile adoption update:** CORE adopted the byte-exact lockfile handoff with SHA-256 `edf918e39fb9ac4752afd318001f887fbed2b6cc549d444b54db160132d3a6dd` as `rust-core/Cargo.lock`. CORE verified the hash, parsed 60 locked packages, confirmed UniFFI `0.33.0`, and diff-checked the workspace plus all five crate manifests against PLATFORM's handoff tree (identical). Source/provenance: run `49854240269`, PLATFORM head `e2a74cfe8aa2582e539cb2c70f67d8f7032eb4a9`; that historical handoff did not itself prove later CORE source or native execution.
- **PLATFORM follow-up observed (historical runs):** initial run `49836463149` on PR #8 head `c377fa1ae2da521f55b85a89d067dde6825c7c9c` generated Kotlin and built/verified the ARM64 16 KiB ELF but failed Gradle compilation because the adapter referenced `BridgeError.Json` while generated bindings expose `BridgeException.Json(errorJson)`. PLATFORM fixed the mismatch. Native runs `49838044142` and `49838993693` on PLATFORM PR-tree heads passed Kotlin generation, bridge/JVM compilation/tests, ARM64 ELF 16 KiB verification, and (for `49838993693`) native-enabled debug APK audit; Issue #29 is closed. These runs do not test the current digest source `6324c3d3a0b1b9060f9fb32b039a425b81bdb72b`. The original temporary lockfile/binding artifact download returned EOF, but lockfile delivery was later resolved through the separate verifiable handoff from run `49854240269`; CORE adopted the exact bytes as `rust-core/Cargo.lock` (SHA-256 `edf918e39fb9ac4752afd318001f887fbed2b6cc549d444b54db160132d3a6dd`). This historical handoff is not native, JNI/device, or distribution-license evidence for the current digest source. Separate Android check `49838994841` failed generically and logs did not expose a cause.

CORE added a separate UniFFI proc-macro surface in `rust-core/stat-ffi` while preserving the existing host-Rust API used by `qa/engine-probe`. The dependency is pinned exactly to UniFFI `=0.33.0`, inspected from upstream `mozilla/uniffi-rs` tag `v0.33.0` at commit `39baae76c21fc47603f890d702072254592f7dd8`; upstream declares the crate license as `MPL-2.0`. `stat-ffi` now requests `cdylib` + `rlib`, uses namespace `statforge`, and configures Kotlin package `id.statforge.bridge` with Java 8 compatibility for the app's minSdk 26.

## ABI inventory for downstream generation

This inventory is taken from `rust-core/stat-ffi/src/lib.rs` at source commit
`6324c3d3a0b1b9060f9fb32b039a425b81bdb72b`; it is not reconstructed from a
binding or from the APP interface.

### Exported names and return behavior

- Global functions: `engine_info() -> String`, `list_methods() -> String`,
  `list_sample_datasets() -> String`, and throwing
  `new_session() -> Session`.
- `Session` methods returning a throwing `String`:
  `dataset_open`, `load_sample_dataset`, `dataset_rows`, `dataset_info`,
  `dataset_column_profile`, `dataset_apply`, `dataset_undo`, `dataset_redo`,
  `dataset_save`, `validate_request`, `model_import`, `project_save`,
  `project_open`, and `export_table`.
- `Session` methods returning a throwing `Job`: `run_method` and `run_script`.
- `Job.poll() -> String` never throws across the generated ABI: a caught panic
  is represented by a `failed` poll envelope containing `E_INTERNAL`.
  `Job.cancel()` returns Unit and can throw a generated bridge exception.
- `dataset_info` is an additive export beyond the frozen A.7.1 list. PLATFORM
  does not need it to implement the current APP `EngineGateway`, but generated
  bindings will contain it and consumers may use it additively.

The source adapters deliberately retain the exported snake-case names above.
The generated Kotlin API and symbol glue must come from UniFFI 0.33.0 rather
than from a handwritten name conversion.

### Kotlin type map

| Rust ABI type | UniFFI 0.33.0 Kotlin type | APP adapter type / required conversion |
| --- | --- | --- |
| `String` | `String` | direct |
| `u64` (`dataset_rows.offset`) | `ULong` | range-check APP `Long`, then `toULong()` |
| `u32` (`limit`, `col`) | `UInt` | range-check APP `Int`, then `toUInt()` |
| `Vec<u32>` (`cols`) | `List<UInt>` | range-check every `IntArray` member |
| `Option<String>` (`run_script.dataset_id`) | `String?` | direct nullable value; `null` is passed as `None` |
| `Arc<Session>` / `Arc<Job>` | generated object handle | wrap in APP `EngineSession` / `EngineJob` |
| `Result<T, UniFfiBridgeError>` | `T`, throwing `BridgeException` | catch `BridgeException.Json`, forward `errorJson` unchanged |
| `Result<(), UniFfiBridgeError>` | Unit, throwing `BridgeException` | same error conversion |

`run_script(None)` is converted internally to the existing empty dataset ID
and therefore produces `E_DATASET_NOT_FOUND` when the script needs a dataset;
it is not converted to the text `"null"`. Unsigned conversions belong in
PLATFORM's `NativeEngineGateway`: negative APP values and values outside the
Rust width must be rejected before calling the generated binding.

Rust `BridgeError { error_json: String }` remains the host-facing error. The
UniFFI enum has exported name `BridgeError` and one `Json { error_json }` case,
but UniFFI 0.33.0 generates Kotlin `BridgeException.Json(errorJson)`. The
exception's `errorJson` is the complete A.7.6 payload. PLATFORM must not
rebuild it from `message`, because doing so would discard fields such as
`code`, `suggested_actions`, `details`, and `technical`.

### Object lifecycle and concurrency

1. `new_session` returns a reference-counted `Session`. A session owns its
   dataset registry and history behind a mutex; sessions do not share that
   mutable state. Releasing the generated foreign handle releases its Rust
   reference when no other reference remains.
2. `run_method` and `run_script` return a reference-counted `Job` immediately
   and execute on a named Rust worker thread. The job owns a cancellation flag
   and a mutex-protected snapshot; APP may poll it from a background thread at
   the A.7.1 rate of 10–20 Hz.
3. `poll` reports `queued`, `running`, `succeeded`, `failed`, or `cancelled`.
   A successful `result`, or a terminal `error`, remains in every subsequent
   snapshot while the `Job` handle is alive.
4. `cancel` is idempotent: it marks only `queued` or `running` work and does
   not rewrite an already terminal state. Cancellation is cooperative rather
   than thread interruption; compute loops observe the atomic flag and finish
   with `cancelled` / `E_CANCELLED`.
5. Closing/dropping a Kotlin wrapper must release the generated object handle,
   but dropping a `Job` is not the cancellation API. PLATFORM's APP wrapper
   must call `cancel` when cancellation is intended, then release its handle.
   No CORE method requires an explicit `Session.close` or `Job.close` ABI call.

All exported global functions and throwing methods use a `catch_unwind`
boundary that maps panic to A.7.6 `E_INTERNAL`. `poll` uses its special failed
JSON envelope so a polling caller receives a valid terminal snapshot instead
of an exception. Host tests cover exact JSON forwarding, object adapters,
terminal result persistence, and panic conversion; they do not prove JNI or
Android runtime behavior.

## Requested PLATFORM evidence / handoff

1. On source `6324c3d3a0b1b9060f9fb32b039a425b81bdb72b` (or a descendant with no ABI change), generate Kotlin from the built `libstatforge.so`/UniFFI metadata using the pinned 0.33.0 tool and `rust-core/stat-ffi/uniffi.toml`; verify the generated package, callable names, nullable and integer types, `BridgeException.Json.errorJson`, and `Session`/`Job` lifecycle. The PR #8 baseline tree has already generated/compiled the bindings; report any delta from this inventory or attach the short binding-generation log.
2. **Lockfile delivery is satisfied:** CORE adopted `rust-core/Cargo.lock` from the verified handoff described above. The file hash and manifest equality were checked locally; exact-target runs `50002132004` and `50024244117` passed with the lockfile present. Current digest-source run `50454079568` also passed `cargo-deny`. Treat distribution-policy approval separately from those dependency gates.
3. Build the ARM64 Android `.so` using the intended NDK path, verify `libstatforge.so` has 16 KiB ELF load alignment, and run native gateway tests. Host `cargo test`/Clippy, Rust-side facade tests, and the earlier APP APK audit are not Android or JNI evidence.

Please do not infer that GPL/MPL redistribution is approved from metadata or `cargo-deny`; distribution licensing is a separate A.9 decision. C1 remains open until these downstream gates and the remaining A.7.1 implementation work are evidenced.
