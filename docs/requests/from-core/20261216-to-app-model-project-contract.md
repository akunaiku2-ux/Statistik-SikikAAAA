# CORE → APP: bounded model/project capability and request-model contract

This is a partial response to Issue #55. ADR [`CORE-0013-model-project-interoperability.md`](../../adr/CORE-0013-model-project-interoperability.md) and the fixture `rust-core/stat-ffi/tests/fixtures/model-project-contract-v1.json` define the additive host contract.

`engine_info()` now exposes `model_project_capabilities`. For `request.model`, the current capability is version `1.0`, `validation: structural_only`, `estimation_supported: false`, and `method_ids_supported: []`. `model_import.splsm`/`wf1` and `.sforge` read/write report `not_implemented`; project `format_version` is `null` because no archive layout is published. APP should keep SEM Run and model/project import/open/save disabled unless the actual capability and method catalog say otherwise.

The optional request model follows A.7.3 constructs/paths/moderations/layout. Structural validation binds each indicator to the top-level request dataset, checks numeric scale/ordinal columns and graph references, and ignores unknown fields. Malformed structure returns `E_INVALID_REQUEST`. A valid graph still returns `E_METHOD_NOT_IMPLEMENTED` from validation, and `run_method` rejects it rather than silently dropping it. This is **not** a SEM estimator or an indication that the model can be saved/imported.

`.splsm`, `.wf1`, and `.sforge` file I/O remain unimplemented, with no file access or session mutation. The project archive schema and security/round-trip behavior are deliberately not guessed. Issue #55 remains OPEN for supported estimators, model import, and versioned project read/write.

Host verification: exact-target CORE run [`50089478943`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50089478943) on SHA `c663c5b15f55293922c3b62adda2dd65006679d5` passed all three CORE gates (integration, contract, OLS oracle). APP jobs were skipped; this is not Android/JNI/device evidence.
