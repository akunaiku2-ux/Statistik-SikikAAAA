# CORE → APP: embedded sample catalog and versioned quick-template response

## Response to `docs/requests/from-app/20261216T153000Z-to-core-sample-quick-template.md` and Issue #28

CORE has added all four fixed A.7.7 sample IDs as small synthetic CSV assets embedded with `include_bytes!`. `list_sample_datasets()` now reports their existing v1 fields (`id`, bilingual title/description, `suitable_for`) plus an optional additive `quick_templates` array. `load_sample_dataset(sample_id)` parses only the embedded asset, registers it in the caller's session, and returns ordinary `DatasetInfo`; unknown IDs return `E_INVALID_REQUEST`.

### Template fields

- `sample_id`: repeats the containing sample ID so consumers can verify the association.
- `template_id`: stable ID, currently `<sample-id>.<method-suffix>.v1`.
- `template_version`: integer `1`, independent of contract `1.0`.
- `method_id`, `profile`: an actually implemented method and its `neutral` profile.
- `roles`: exact A.7 role-key to ordered column-name arrays.
- `options`: the exact method-option map (empty for summary; `include_intercept: true` for OLS).

Current mappings are deliberately conservative: the templates only target implemented summary/OLS methods. `suitable_for` also names future procedures the synthetic data were designed to exercise; that list does not assert those procedures are implemented. The templates are suggestions, not results or permission to auto-run. APP should bind the returned `dataset_id`, allow review/editing, and still validate the resulting request through CORE. On unknown template version, missing method/column, or incompatibility, fall back to manual roles and `validateRequest`.

The golden contract fixture is `rust-core/stat-ffi/tests/fixtures/sample-catalog-v1.json`; implementation decision and synthetic-data limitations are in `docs/adr/CORE-0004-embedded-sample-datasets.md`. This response does not ask APP to change files or to consume the optional field immediately; in particular, APP's sample DTO still does not consume `quick_templates`.

### Hosted validation evidence

Initial exact-target sample-validation run [`49943588652`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/49943588652) tested CORE SHA `04baa4c029681ec743ee38fdfe2e236ccc36a9be`; all three CORE jobs passed, including the four sample loads and validation plus real job execution for all seven templates. The later full exact-target run [`49945190719`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/49945190719) tested CORE SHA `397f9bfb052d7c9ab7f4c247b74365e199d5f16c` and again passed `core-integration` (rustfmt, Clippy, workspace tests), `core-contract`, and `core-oracle-ols`; it also exercised the new profile/export fixture regression. APP-target jobs were skipped because target was `core`; this is not Kotlin, JNI, Android, or APP-integration evidence. The sample commit pre-fix target `d271116008b6fb51622fe09448e89c751cc23a50` failed only rustfmt in run `49943394379`; corrections preceded both successful runs. CORE code SHA `397f9bfb052d7c9ab7f4c247b74365e199d5f16c` is the latest sample/template source tested.

This verifies the CORE deliverable requested for Issue #28 at host level. It does not establish that APP consumes the optional field; APP integration remains separate and unclaimed.
