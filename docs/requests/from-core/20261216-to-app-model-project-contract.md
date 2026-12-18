# CORE → APP: bounded model-import and request-model contract

This is a partial response to Issue #55. ADR [`CORE-0013-model-project-interoperability.md`](../../adr/CORE-0013-model-project-interoperability.md) and fixture `rust-core/stat-ffi/tests/fixtures/model-project-contract-v1.json` define the additive host contract.

## Capabilities and APP behavior

`engine_info()` exposes `model_project_capabilities`. For `request.model`, the capability is version `1.0`, `validation: structural_only`, `estimation_supported: false`, and `method_ids_supported: []`. A structurally valid model request is still not estimable; keep SEM Run unavailable unless the method catalog explicitly exposes an implemented estimator.

`model_import.splsm` reports `supported_subset`, importer version `1.0`, and a 16 MiB file limit. `model_import.wf1` reports `not_implemented`. The `.splsm` result has `status: partial`, `format_version: null`, an unbound dataset binding, the mapped graph, and a `W_MODEL_IMPORT_PARTIAL` warning. APP must not present this as a complete SmartPLS project or a runnable SEM model.

Current `main` exposes a bounded `.sforge` `project_save`/`project_open` profile through `engine_info().model_project_capabilities`: `read`/`write` are `supported_subset`, with ZIP32, one stored `project.json` entry, a 16 MiB archive limit, a 4 MiB JSON limit, and an active-session dataset ID/revision binding with a non-cryptographic fingerprint. Exact-target hosted run [`50207808663`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50207808663) tested source SHA `3e2e2074d6a97c0a1bc79682f71e7f0292bc841c` and passed all three CORE gates. This profile stores the model manifest only; it embeds no dataset or Parquet and cannot reopen unless the matching dataset is already registered in the active session. It is not the B.4 persistent project format or a lossless project/data round trip. APP should treat it only as a limited manifest operation with an already-loaded matching dataset, not as general `.sforge` project support.

PR [#121](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/pull/121) adds acceptance of standard ZIP32 regular-file producer metadata for the same restricted stored-entry profile and a Python `zipfile` fixture. Its Rust/workspace checks passed on SHA `9acf77f645bd5ad925e5eb3831e20708b8c9cc68` in run [`50216613699`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50216613699); on tested code head `9acf77f645bd5ad925e5eb3831e20708b8c9cc68`, `gh pr checks 121` showed all non-skipped checks passing; `native-engine` and the three report-only regression checks were skipped. PR #121 was squash-merged into main at `e4653aa56714cf4da8bf8fdb07e90349943e8946`. These hosted results do not establish JNI/device execution or distribution approval. The test does not broaden project semantics or establish Parquet, JNI/device behavior, or distribution approval.

## Bounded `.splsm` subset

The importer accepts only an attribute-free `<model>` root with direct `<manifest>`, `<latent>`, and `<connection>` children. Latent→manifest edges map to reflective indicators, manifest→latent to formative indicators, and latent→latent to structural paths. The importer requires valid unique graph references and at least one direct indicator with a consistent direction per latent construct. It rejects unsupported/malformed elements and attributes, invalid graphs, DTD/entity declarations, unsupported encodings, non-whitespace text, and files above 16 MiB. It does not bind dataset columns, import estimator settings or manifest layout, estimate a model, or mutate session data.

This is a strict structural subset, not full SmartPLS interoperability; `.wf1` import, SEM estimators, and validated project-file interoperability remain unavailable. `format_version: null` is intentional: importer version `1.0` does not claim a vendor file-format version.

## Structural request behavior

The optional request model follows A.7.3 constructs/paths/moderations/layout. Structural validation binds each indicator to the top-level request dataset, checks numeric scale/ordinal columns and graph references, and ignores unknown fields. Malformed structure returns `E_INVALID_REQUEST`. A valid graph still returns `E_METHOD_NOT_IMPLEMENTED` from validation, and `run_method` rejects it rather than silently dropping it. This is not a SEM estimator or an indication that the model can be saved/imported as a project.

## Host verification and limits

Exact-target CORE run [`50112916990`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50112916990), targeting immutable source SHA `9b27bc80076eccbdf86a80d7daa2874665449a57`, passed all three CORE jobs: `core-integration` (rustfmt, Clippy, workspace tests), `core-contract`, and `core-oracle-ols`, including the optional polynomial NIST diagnostic. The `.splsm` fixture and importer regression tests are included in the Rust workspace test run. APP jobs were skipped; this is not Android/JNI/device evidence. The validation-only `request.model` slice separately passed exact-target run [`50090554262`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50090554262) on SHA `e6fccc145308b37624adaa9058f6122f880fc7e9`.
