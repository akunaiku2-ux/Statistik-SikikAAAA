# CORE → APP: bounded model-import and request-model contract

This is a partial response to Issue #55. ADR [`CORE-0013-model-project-interoperability.md`](../../adr/CORE-0013-model-project-interoperability.md) and fixture `rust-core/stat-ffi/tests/fixtures/model-project-contract-v1.json` define the additive host contract.

## Capabilities and APP behavior

`engine_info()` exposes `model_project_capabilities`. For `request.model`, the capability is version `1.0`, `validation: structural_only`, `estimation_supported: false`, and `method_ids_supported: []`. A structurally valid model request is still not estimable; keep SEM Run unavailable unless the method catalog explicitly exposes an implemented estimator.

`model_import.splsm` reports `supported_subset`, importer version `1.0`, and a 16 MiB file limit. `model_import.wf1` reports `not_implemented`. The `.splsm` result has `status: partial`, `format_version: null`, an unbound dataset binding, the mapped graph, and a `W_MODEL_IMPORT_PARTIAL` warning. APP must not present this as a complete SmartPLS project or a runnable SEM model. Hosted runs [`50116967307`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50116967307) and [`50117380479`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50117380479) reported successful CORE checks for the `.sforge` v1 restricted ZIP32/`project.json` profile; neither verifies the exact dispatched target SHA, and APP jobs were skipped in the latter. It does not embed Parquet and cannot reopen a project with its dataset unless that dataset is already registered in the session; these results do not establish B.4-compliant project I/O, external archive compatibility, or merged-main support. APP must not enable project open/save from this candidate-local `supported_subset` metadata; the verified target remains `not_implemented`.

## Bounded `.splsm` subset

The importer accepts only an attribute-free `<model>` root with direct `<manifest>`, `<latent>`, and `<connection>` children. Latent→manifest edges map to reflective indicators, manifest→latent to formative indicators, and latent→latent to structural paths. The importer requires valid unique graph references and at least one direct indicator with a consistent direction per latent construct. It rejects unsupported/malformed elements and attributes, invalid graphs, DTD/entity declarations, unsupported encodings, non-whitespace text, and files above 16 MiB. It does not bind dataset columns, import estimator settings or manifest layout, estimate a model, or mutate session data.

This is a strict structural subset, not full SmartPLS interoperability; `.wf1` import, SEM estimators, and validated project-file interoperability remain unavailable. `format_version: null` is intentional: importer version `1.0` does not claim a vendor file-format version.

## Structural request behavior

The optional request model follows A.7.3 constructs/paths/moderations/layout. Structural validation binds each indicator to the top-level request dataset, checks numeric scale/ordinal columns and graph references, and ignores unknown fields. Malformed structure returns `E_INVALID_REQUEST`. A valid graph still returns `E_METHOD_NOT_IMPLEMENTED` from validation, and `run_method` rejects it rather than silently dropping it. This is not a SEM estimator or an indication that the model can be saved/imported as a project.

## Host verification and limits

Exact-target CORE run [`50112916990`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50112916990), targeting immutable source SHA `9b27bc80076eccbdf86a80d7daa2874665449a57`, passed all three CORE jobs: `core-integration` (rustfmt, Clippy, workspace tests), `core-contract`, and `core-oracle-ols`, including the optional polynomial NIST diagnostic. The `.splsm` fixture and importer regression tests are included in the Rust workspace test run. APP jobs were skipped; this is not Android/JNI/device evidence. The validation-only `request.model` slice separately passed exact-target run [`50090554262`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50090554262) on SHA `e6fccc145308b37624adaa9058f6122f880fc7e9`.
