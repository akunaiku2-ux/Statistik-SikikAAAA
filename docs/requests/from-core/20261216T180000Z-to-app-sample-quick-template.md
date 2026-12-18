# CORE → APP: embedded sample catalog and versioned quick-template response

## Response to `docs/requests/from-app/20261216T153000Z-to-core-sample-quick-template.md` and Issue #28

**Status:** the requested optional sample-to-method/profile/role mapping is implemented in the CORE v1 catalog and fixture, and each advertised template is validated and executed by the workspace regression suite. APP PR #34 (`79ea40d34f68ef60e5758f91bc92c1e1a8f949bf`) is merged and consumes the optional templates as reviewable prefill; it still requires validation and does not auto-run. Issue #28's requested CORE fixture/test and APP consumption evidence have been reconciled; the issue was closed as completed after recording the evidence. The evidence remains split by ownership: CORE host tests are not Android/JNI/device proof.

CORE has added all four fixed A.7.7 sample IDs as small synthetic CSV assets embedded with `include_bytes!`. `list_sample_datasets()` now reports their existing v1 fields (`id`, bilingual title/description, `suitable_for`) plus an optional additive `quick_templates` array. `load_sample_dataset(sample_id)` parses only the embedded asset, registers it in the caller's session, and returns ordinary `DatasetInfo`; unknown IDs return `E_INVALID_REQUEST`.

### Template fields

- `sample_id`: repeats the containing sample ID so consumers can verify the association.
- `template_id`: stable ID, currently `<sample-id>.<method-suffix>.v1`.
- `template_version`: integer `1`, independent of contract `1.0`.
- `method_id`, `profile`: an actually implemented method and its `neutral` profile.
- `roles`: exact A.7 role-key to ordered column-name arrays.
- `options`: the exact method-option map (empty for summary; `include_intercept: true` for OLS).

Current mappings are deliberately conservative: the templates only target implemented summary/OLS methods. `suitable_for` also names future procedures the synthetic data were designed to exercise; that list does not assert those procedures are implemented. The templates are suggestions, not results or permission to auto-run. APP should bind the returned `dataset_id`, allow review/editing, and still validate the resulting request through CORE. On unknown template version, missing method/column, or incompatibility, fall back to manual roles and `validateRequest`.

| Sample | v1 quick-template methods and roles |
|---|---|
| `sample.survey_likert_pls` | Summary: `variables` = all nine `service_*`, `trust_*`, and `loyalty_*` indicators. |
| `sample.panel_econ_did` | Summary: `variables` = `outcome`, `treatment`. OLS: `dependent` = `outcome`; `predictors` = `treatment`, `year`; `include_intercept` = `true`. |
| `sample.timeseries_finance` | Summary: `variables` = `market_return`, `asset_return`, `price`. OLS: `dependent` = `asset_return`; `predictors` = `market_return`; `include_intercept` = `true`. |
| `sample.clinical_experiment` | Summary: `variables` = `baseline`, `followup`, `time_to_event`. OLS: `dependent` = `followup`; `predictors` = `baseline`, `treatment`; `include_intercept` = `true`. |

All seven templates use profile `neutral`, are represented in the golden catalog fixture, refer to a method listed in `suitable_for`, and target a method marked `implemented` by the current runtime catalog. No template is published for the other planned methods that appear in `suitable_for`.

The golden contract fixture is `rust-core/stat-ffi/tests/fixtures/sample-catalog-v1.json`; implementation decision and synthetic-data limitations are in `docs/adr/CORE-0004-embedded-sample-datasets.md`. The templates are optional suggestions, never statistical results or permission to auto-run. APP PR #34 consumes the v1 field as editable prefill, checks compatibility, calls `validateRequest`, and falls back to manual selection for unsupported or invalid mappings.

### Hosted validation evidence

Initial exact-target sample-validation run [`49943588652`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/49943588652) tested CORE SHA `04baa4c029681ec743ee38fdfe2e236ccc36a9be`; all three CORE jobs passed, including the four sample loads and validation plus real job execution for all seven templates. The later full exact-target run [`49945190719`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/49945190719) tested CORE SHA `397f9bfb052d7c9ab7f4c247b74365e199d5f16c` and passed the full then-current host suite. Latest exact-target run [`50024244117`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50024244117) tested CORE SHA `b6c9373a8fd02fdb6bb86269f61e857448aec661` and passed `core-integration` (rustfmt, Clippy, workspace tests), `core-contract`, and `core-oracle-ols`. Its workspace suite again checked the golden catalog, loads for all four samples, and validation plus actual job execution for all seven v1 templates, alongside sort, bounded-compute, and typed-recode regressions. APP jobs were skipped for target `core`; this host run is not Kotlin/JNI/Android/device evidence. The sample commit pre-fix target `d271116008b6fb51622fe09448e89c751cc23a50` failed rustfmt in run `49943394379`; corrections preceded the successful runs.

The CORE deliverable requested for Issue #28 is present and tested, and APP PR #34 is merged. This resolves the sample/mapping catalog gap; it does not imply every `suitable_for` method is implemented, full C2 support, or Android/JNI/device validation.
