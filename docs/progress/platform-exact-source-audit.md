# Exact-source PLATFORM audit — 2026-12-18

License/ABI source read-back: main `97b8e5409c17b4679c4ec5cd74aba7457f52b7d0`. The P7 follow-up below separately uses main `e20b9b32f7b4026a3972ee7ae3a0ce1938eb1164`. No APP or CORE source was changed. This separate record avoids overlap with active PR #182's monitoring edits.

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

## Exact-main P7 follow-up

- Main `e20b9b32f7b4026a3972ee7ae3a0ce1938eb1164` (the documentation-only result of PR #184) has push Guard `50264820562`: `actionlint` and `guard` SUCCESS; `ownership` SKIPPED.
- Oracle `50264948311` has exact `head_sha` `e20b9b3…`; `summary-engine` and `generate` SUCCESS, regression-report jobs SKIPPED. Its annotation reports 17 methods, 24 numeric passes, and 180 `not_implemented`; planned cases are not numerical passes.
- Performance `50264965934` has the same exact `head_sha` and SUCCESS. At 100,000 rows × 30 columns it reports 159.526 ms, 101,040 KiB peak RSS, and 5.084 ms cancel. Baseline is null and regression comparison is `not_run`.
- Native Android E2E `50264979306` has the same exact `head_sha`; `native-engine` SUCCESS with `hardware-kvm`, while `compile-test` is SKIPPED for dispatch. Artifact `17213022019` exists in metadata, but its contents and XML count were not independently inspected.
- Run/job metadata and check-run annotations were read back. Oracle/performance job-log downloads returned the known Azure EOF limitation, so no unobserved log or artifact content is claimed. An independent cross-agent run `50265348661` was observed on this SHA and later failed `app-instrumentation`: `navigationAdaptsToNarrowAndWideConstraints` reported `Selected = 'false'`; XML was 92 passed/1 failure/0 error/0 skipped on hardware-KVM. APP issue **#186** is OPEN; no duplicate dispatch, exact APP candidate SHA, or cross-agent Completion Audit is claimed.

## Boundaries and next action

- Do not infer physical ARM64, bootstrap 5,000×, production signing/distribution approval, or a cross-agent Completion Audit from these source checks or P7 runs.
- Do not create duplicate P7 or cross-agent dispatches. Issue #22 remains OPEN with P7 comment `7836208376`; #87 remains OPEN for license/distribution review. Preserve exact run heads and skipped/not-run results in subsequent triage.

## Exact APP follow-up after the previous #186 failure

- At dispatch time PR #99 exact head was `1e5d2247ec71f2986813587cd62fa158cc61841c`. Dispatched `ci-cross-agent.yml` with that literal `commit_sha`, `target=app`, `instrumentation=true`, and software emulation disabled. Exact preflight succeeded; run `50270875615` has all APP integration/release-flow/instrumentation/package-audit jobs SUCCESS.
- Instrumentation annotation: 94 XML records passed, zero failures/errors/skips, `hardware-kvm`. The exact candidate contains `navigationAdaptsToNarrowAndWideConstraints()` with the `workspace_Analyze.performClick().assertIsSelected()` assertion intact. Thus the prior #186 selection failure does not reproduce in the complete instrumentation run on this exact candidate. This also confirms the earlier unresolved `ExperimentalComposeUiHostApi` and `click` compilation errors are not present on this exact newer candidate.
- Artifact `17215548074` download via `gh run download 50270875615 --name app-instrumentation-results` failed EOF through Azure Blob. No individual XML row is claimed. Result is emulator evidence only, not physical ARM64 or TalkBack. Findings posted to #186/#180; issue state remains owner-managed.

## Exact APP regression and exact fix verification after P7 e7428d2

- APP code SHA `8e7f634740497a4b9246dad529e301b05f892f0c` was explicitly dispatched and failed run `50272797240`: the profile selection `ButtonGroup` exceeded available width on a constrained layout (`maxWidth(129) < minWidth(328)`), 94 passed/1 failure/0 error/0 skipped. APP issue #193 was opened.
- APP fix SHA `d87b3cf4d925aaccf960c4c839e7ad5a581e5d71` was explicitly dispatched in run `50274058186`; preflight, APP integration/release-flow/instrumentation/package audit all SUCCESS, with 95/0/0/0 XML records and hardware-KVM. The selected workspace test assertion and new navigation test are retained in the exact candidate source. This establishes the regression did not reproduce on the exact fix SHA.
- Current PR #99 head `4459aa840649c3d8973ee07e1f0c9f4bf77c37af` is documentation-only after `d87b3cf`, and its code-oriented PR checks pass; native-engine is skipped on PR. This does not make physical ARM64/TalkBack claims; artifact download remained unavailable (EOF).
- PLATFORM PR #182 was squash-merged as `2b726594876b062ed3134b859840ad41cd6b2321`; post-merge Guard `50272614792` passed guard/actionlint, with ownership skipped for push-main.

## APP quick sample split import exact-target follow-up

- Current PR #99 code SHA `c59a8dedca5d6c6dec9d1dc3d2cfd68c747d1f9c` was explicitly targeted in cross-agent run `50275999041`; preflight, APP build/integration, release-flow, instrumentation, and package audit passed.
- Instrumentation reported 96 XML pass / 0 failure / 0 error / 0 skipped on hardware-KVM and explicitly annotated `quickSampleSplitButtonLoadsSampleFromImportAction` as passed. The split selection/cancel test was also explicitly annotated passed. No physical ARM64/TalkBack assertion is made.
- The candidate is the current PR #99 head and its hosted compile, Android, native-prerequisite and audit checks pass; native-engine is skipped on PR events. Run artifact remains uninspected and is not required to claim the strict annotated count; no raw XML payload is quoted.
