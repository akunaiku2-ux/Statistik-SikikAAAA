# ADR CORE-0013: bounded SEM model-request and project capability contract

**Status:** accepted for the structural request-validation slice; model estimation, model-file import, and project-file support remain unimplemented.

## Context

Charter A.7.3 gives `request.model` a SEM graph shape, while Issue #55 asks for dataset binding, accepted IDs, supported methods, and explicit model/project capabilities. At this revision all SEM registry methods remain `planned`; `model_import` (`splsm`/`wf1`) and `.sforge` project read/write are also explicit `E_METHOD_NOT_IMPLEMENTED` paths. Reporting a valid graph as a computed model or representing JSON as a `.sforge` archive would be misleading.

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
- `model_import.splsm` and `.wf1` are `not_implemented`;
- `project.format = "sforge"`, `read`/`write` are `not_implemented`, and `format_version = null` because no archive format version has been published.

This is additive to `engine_info`; v1 consumers must ignore unknown fields. The fixture at `rust-core/stat-ffi/tests/fixtures/model-project-contract-v1.json` pins the capability object, a valid structural request, and invalid graph/dataset mutations.

## Decision: do not claim file interoperability yet

`model_import` for `splsm` and `wf1`, plus `project_save`/`project_open` for `sforge`, remain explicit non-implemented paths. These calls do not open, create, or mutate files or session datasets. Their capability status is machine-readable. No ZIP/Parquet archive layout, model-import success JSON, dataset identity/revision persistence semantics, or file-size limits are promised yet.

Implementing `.sforge` requires a tested ZIP + Parquet + JSON format, atomic writes/loads, and hostile-archive protections (entry count, total uncompressed size, compression ratio, path traversal, duplicate entries, unsupported versions, and no-mutation-on-failure). Model import additionally needs representative format fixtures and a non-guessing policy for legacy/binary `.wf1`. Until compatible codecs and independent round-trip fixtures can be verified, returning honest `E_METHOD_NOT_IMPLEMENTED` is safer than a nonconforming format or partial archive parser.

## Verification and remaining work

The host regression fixture exercises valid graph structure, forward-compatible unknown fields, duplicate IDs/paths, unknown references, invalid moderation, numeric layout, dataset association/type, method gating, and explicit no-file/no-session-mutation behavior. This bounded increment does **not** close Issue #55, C1/C2, or B.11: SEM methods, `.splsm`/`.wf1` import, and `.sforge` project read/write remain open.


## Exact-target evidence

The candidate at `ec971c7a9f3c8a39e6595758e368ea2c1a637513` first failed run [50088571343](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50088571343) on Rust formatting and on the planned-method contract, because profile rejection preceded the planned-method status. Commit `a515211` fixed those regressions; follow-up commit `c663c5b` added direct typed-engine protection against silently ignoring a model plus unknown-method handling. Exact-target CORE run [50089478943](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50089478943), dispatched with immutable target SHA `c663c5b15f55293922c3b62adda2dd65006679d5`, passed `core-integration` (rustfmt, Clippy, workspace tests), `core-contract`, and `core-oracle-ols`, including the optional polynomial NIST diagnostic. APP jobs were skipped. The evidence is host-only and does not establish JNI/device execution, model/project file support, or distribution-license acceptance.
