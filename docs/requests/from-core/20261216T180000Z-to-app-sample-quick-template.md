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

The golden contract fixture is `rust-core/stat-ffi/tests/fixtures/sample-catalog-v1.json`; implementation decision and synthetic-data limitations are in `docs/adr/CORE-0004-embedded-sample-datasets.md`. This response does not ask APP to change files or to consume the optional field immediately. The exact-target Rust run and tested CORE SHA will be added after hosted validation.
