# Exact-source PLATFORM audit — 2026-12-18

Source read-back: main `97b8e5409c17b4679c4ec5cd74aba7457f52b7d0`. This is a read-only audit; no APP or CORE source was changed. The active PR #182 separately tracks the P7 dispatch/rebase monitoring, so this record is limited to non-overlapping license and static ABI evidence.

## License source evidence

- Local `tomllib` inspection found `license = "GPL-3.0-only"` in all five CORE crate manifests: `rust-core/stat-linalg/Cargo.toml`, `stat-data/Cargo.toml`, `stat-engine/Cargo.toml`, `stat-lang/Cargo.toml`, and `stat-ffi/Cargo.toml`. The root `LICENSE` is GPLv3.
- `qa/bridge-bindgen/Cargo.toml` also declares `GPL-3.0-only` and `publish = false`. It is a separate build-tool workspace; no APK linkage is inferred from that declaration.
- `deny.toml` has path-scoped exceptions for the five CORE crates, and `scripts/check_cargo_licenses.py` exempts only exact owned package names/manifest paths. Local `qa/licenses` (6 tests) and `qa/cargo-license-gate` (19 tests) passed. `scripts/check_bridge_readiness.py` reported ready with UniFFI `0.33.0`.
- Cargo/Rust is unavailable in the sandbox. No fresh `cargo metadata`, `cargo deny`, APK dependency attribution, complete NOTICE review, GPL/A.9 resolution, production signing, or distribution approval is claimed. Issue #87 remains OPEN; PLATFORM comment `7835997284` records this read-back.

## Static ABI evidence

- A read-only parser compared `EngineGateway.kt`, `NativeEngineGateway.kt`, and `rust-core/stat-ffi/src/lib.rs`. All 21 required contract methods (excluding Kotlin `close`) have adapter overrides; no required override is missing.
- After camelCase-to-snake_case mapping, every required name is present in the Rust UniFFI global exports or object methods. The global exports are `engine_info`, `list_methods`, `list_sample_datasets`, and `new_session`.
- The adapter uses `BridgeException.Json` and retains checked `Int`/`Long` to `UInt`/`ULong` conversions.
- This is static source coverage only. Cargo, JDK, Android SDK, and emulator tools are unavailable, so no freshly generated Kotlin compilation, exact-current ARM64 `.so`/16 KiB ELF build, JNI/device execution, complete ABI handoff, or distribution approval is claimed. Issue #22 remains OPEN; PLATFORM comment `7836013627` records the audit.

## Boundaries and next action

- Do not infer physical ARM64, bootstrap 5,000×, production signing/distribution approval, or a cross-agent Completion Audit from these source checks.
- Retry the exact-main Oracle/performance/native dispatches when the Actions API quota recovers; use an immutable SHA and record the actual run head rather than extrapolating earlier results.
