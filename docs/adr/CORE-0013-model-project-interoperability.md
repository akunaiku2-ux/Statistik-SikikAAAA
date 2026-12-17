# ADR CORE-0013: bounded SEM model-request and project capability contract

**Status:** The validation-only `request.model` contract is accepted. The bounded `.splsm` structural importer v1.0 is host-validated as a `supported_subset` on CORE SHA `9b27bc80076eccbdf86a80d7daa2874665449a57`. SEM estimation, full SmartPLS interoperability, `.wf1`, and complete project-file interoperability remain unavailable. The JSON-only ZIP32 `.sforge` candidate passed hosted CORE validation in run [`50116967307`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50116967307), but it omits the Parquet data payload required by master prompt B.4; native project I/O remains unimplemented in the verified product scope.

## Context

Charter A.7.3 gives `request.model` a SEM graph shape, while Issue #55 asks for dataset binding, accepted IDs, supported methods, and explicit model/project capabilities. All SEM registry methods remain `planned`; importing a model graph does not implement estimation, and a partial `.splsm` parse is not full SmartPLS interoperability. The `.sforge` candidate now passes Rust formatting, compilation, workspace tests, and hosted CORE validation, but it only round-trips a restricted JSON-only ZIP profile against a dataset already registered in the session. It does not implement the B.4 Parquet-backed archive and must not be presented as native project support.

## Decision: model request v1.0 is validation-only

The optional `request.model` member is parsed as a structural SEM specification. The consumer ignores unknown fields for A.10 forward compatibility. The known shape follows A.7.3 and requires `constructs`, `paths`, `moderations`, and `layout`:

- Each construct has a unique, nonblank `id`, nonblank `name`, `mode` exactly `reflective`, `formative`, or `composite`, and an `indicators` array. A regular construct must name at least one indicator. A construct with `higher_order` may have no direct indicators.
- `higher_order`, when present, has at least two distinct `lower` construct IDs and `approach` exactly `repeated_indicators` or `two_stage`. Every referenced construct must exist and may not reference itself.
- Each path has distinct, existing `from` and `to` construct IDs. Duplicate directed paths are rejected.
- Each moderation has an existing `moderator`, `path_from`, and `path_to`; the moderator must differ from both endpoints, the moderated directed path must exist, and `approach` is `two_stage` or `product`. Duplicate moderator/path triples are rejected.
- `layout` is an object keyed by existing construct IDs. Entries may be omitted; each supplied point requires finite numeric `x` and `y`.
- Each direct indicator must exist in the top-level request's session dataset and have numeric `f64`/`i64` storage with `scale` or `ordinal` measure. A model has no separate dataset ID; this binding is intentional.

Parser bounds: 256 constructs/layout entries, 4,096 total indicators, 4,096 paths, 4,096 moderations, and 256 UTF-8 bytes per model text field. The validator checks structural references and dataset binding only; it does not claim identification, estimability, measurement-model validity, convergent validity, or fit quality. It does not reject structural-path cycles as a universal rule; any estimator-specific graph constraints belong to a future implemented method.

`validate_request` returns `E_INVALID_REQUEST` for malformed structure, wrong method family, missing indicators, or incompatible indicator types. A structurally valid model returns `E_METHOD_NOT_IMPLEMENTED` with an explicit message because no SEM estimator is available; it does not return `ok:true`. `run_method` also refuses a model payload: SEM IDs return `E_METHOD_NOT_IMPLEMENTED`, and non-SEM IDs return `E_INVALID_REQUEST`. No model payload is silently discarded.

`engine_info()` adds the optional `model_project_capabilities` object:

- `request_model.spec_version = "1.0"`, `validation = "structural_only"`, `estimation_supported = false`, and an empty `method_ids_supported` array;
- `model_import.splsm = "supported_subset"`, `splsm_importer_version = "1.0"`, and `splsm_max_file_bytes = 16777216`; `model_import.wf1 = "not_implemented"`;
- The verified product target `9b27bc8` reports `.sforge` read/write as `not_implemented`. The branch candidate at source SHA `d405393f12fcb31d01988f8ae8ae64377f13be63` passes run [`50116967307`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50116967307) for a single stored `project.json` ZIP32 profile and exposes candidate-local capability metadata, but embeds no dataset bytes/Parquet and is not the B.4 native project format.

This is additive to `engine_info`; v1 consumers must ignore unknown fields. The fixture `rust-core/stat-ffi/tests/fixtures/model-project-contract-v1.json` pins the capability object, a valid structural request, invalid graph/dataset mutations, and the bounded `.splsm` result.

## Decision: `.splsm` imports only a strict structural subset

The v1.0 importer accepts a bounded XML shape with an attribute-free `<model>` root and direct child `<manifest>`, `<latent>`, and `<connection>` elements. It maps latent-to-manifest edges to reflective indicators, manifest-to-latent edges to formative indicators, and latent-to-latent edges to directed structural paths. Every imported latent construct needs one unambiguous indicator direction and at least one direct indicator; duplicate IDs/indicator bindings/paths, unknown endpoints, self paths, and invalid model graphs are rejected.

The importer returns `status: "partial"`, importer version `1.0`, an unbound dataset binding, the imported graph, and a `W_MODEL_IMPORT_PARTIAL` warning. Dataset binding, estimator settings, and manifest layout are omitted. The 16 MiB file bound is enforced. Unsupported elements or attributes, malformed XML, text content, DTD/entity declarations, unsupported encodings, and invalid graph structure are rejected; the importer does not execute XML declarations, resolve entities, mutate a Session, or estimate a model. `format_version` remains `null`: importer version does not claim a SmartPLS file-format version.

This strict subset is not full SmartPLS compatibility and does not promise preservation of arbitrary project metadata, measurement options, layouts, estimator settings, dataset identity, or binary/legacy content.

## Decision: do not claim `.wf1` or `.sforge` interoperability

`.wf1` model import remains unimplemented. `.sforge` save/open are not supported by the verified product target recorded here. The local v1 candidate passes Rust formatting, compilation, unit/workspace tests, and hosted CORE validation in run [`50116967307`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50116967307), but only for its JSON-only ZIP32 profile; omitting Parquet means it does not meet the master prompt B.4 native archive contract. No `.wf1` import, SEM estimation, Android/JNI runtime, or full project-interoperability claim follows from the `.splsm` importer or this candidate.

A complete `.sforge` implementation still needs the B.4 Parquet dataset payload, a versioned archive contract, dataset identity/revision semantics that support persistence and reopen, bounded parsing, atomic writes, failure nonmutation, hostile-archive protection, and tests against independently produced or otherwise normative fixtures. `.wf1` additionally needs representative licensed fixtures and a non-guessing policy for legacy/binary variants. Issue #55 remains open.

## Verification and remaining work

The `.splsm` golden fixture and regression tests exercise supported graph mapping, unsupported/malformed/oversized/missing input, encoding/declaration/entity handling, graph validation, FFI behavior, and no-session-mutation guarantees. The separate `.sforge` candidate passed run [`50116967307`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50116967307) at source SHA `d405393f12fcb31d01988f8ae8ae64377f13be63`: Rust format/Clippy/workspace tests, CORE contract, and OLS oracle all passed; its fixture-backed save/open and hostile-archive regressions validate only the restricted JSON-only ZIP profile, not the Parquet-backed native format. Exact-target CORE run [50112916990](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50112916990), targeting immutable source SHA `9b27bc80076eccbdf86a80d7daa2874665449a57`, passed all three CORE jobs: `core-integration` (rustfmt, Clippy, workspace tests), `core-contract`, and `core-oracle-ols`, including the optional polynomial NIST diagnostic. APP jobs were skipped. This host evidence validates only the bounded importer and existing CORE contracts; it is not Android/JNI/device evidence and does not close Issue #55, C1/C2, or B.11.
