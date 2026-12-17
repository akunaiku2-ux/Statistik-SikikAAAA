# CORE-0004 — Deterministic embedded sample datasets and quick templates

- **Status:** accepted for the first bounded C2 sample-data unit.
- **Date:** 2026-12-16 (UTC).
- **Scope:** `stat-ffi` sample catalogue/loading and small synthetic CSV fixtures embedded in the native library. This does not complete C2 or the overall A.7.1 surface.

## Decision

Keep four small, synthetic, UTF-8 CSV fixtures under `rust-core/stat-ffi/assets/samples/` and embed them with `include_bytes!`. `list_sample_datasets()` describes exactly those fixtures; `Session::load_sample_dataset(sample_id)` resolves only a listed fixed ID, decodes the embedded bytes, uses the same strict CSV parser as file import, and registers a normal session-owned `DatasetInfo` with a fresh session-local `dataset_id` and revision zero. No external file, network access, runtime random-number generator, or user input is involved in sample loading. Unknown IDs return `E_INVALID_REQUEST` and do not create a dataset.

The fixtures are intentionally small smoke/teaching datasets, not published observations and not statistical ground truth:

| Fixed sample ID | Rows × columns | Synthetic structure |
|---|---:|---|
| `sample.survey_likert_pls` | 32 × 10 | Nine bounded Likert indicators plus respondent code; correlated service, trust, and loyalty item patterns. |
| `sample.panel_econ_did` | 48 × 5 | Balanced eight-unit, six-year panel; two staggered treatment cohorts and four never-treated units. |
| `sample.timeseries_finance` | 36 × 5 | Monthly market/asset returns, price, and volume; deterministic low/high volatility episodes. |
| `sample.clinical_experiment` | 30 × 7 | Synthetic control/treatment, baseline/follow-up, time-to-event, and event-status variables. |

Literal checked-in bytes make the assets reproducible by construction; no stochastic generation occurs at runtime. A future regenerated fixture must preserve a deterministic generator/version and update the golden fixture and tests together. Column labels/date types are not implied by CSV inference, and the samples do not implement GARCH, DiD, SEM, ANOVA, or survival procedures merely because those IDs appear in `suitable_for`.

## Additive quick-template shape

Each listed sample includes the optional additive `quick_templates` field. A template contains:

```json
{
  "sample_id": "sample.panel_econ_did",
  "template_id": "sample.panel_econ_did.ols.v1",
  "template_version": 1,
  "method_id": "general.reg.ols",
  "profile": "neutral",
  "roles": {"dependent": ["outcome"], "predictors": ["treatment", "year"]},
  "options": {"include_intercept": true}
}
```

The caller binds the `dataset_id` returned by `load_sample_dataset`, supplies the unchanged v1 request envelope (including `contract` and an explicit `seed`), allows the user to inspect/edit the suggested mapping, and calls `validate_request` before `run_method`. Current templates target only the two actually implemented procedures (`general.descriptives.summary` and `general.reg.ols`); `suitable_for` may also name planned procedures for which the sample is designed, but does not claim implementation. A template is not a result, not an automatic execution, and not a validation bypass.

The template version is independent of contract version `1.0`. If a consumer does not recognize the optional field/version, sample or method, or if a suggested column is absent/incompatible, it ignores that suggestion and falls back to manual role selection; the normal request validator remains authoritative. The APP parser already ignores unknown JSON fields. The JSON golden file `rust-core/stat-ffi/tests/fixtures/sample-catalog-v1.json` pins the public sample metadata and template shape.

## Verification and remaining scope

Rust tests exercise the global and UniFFI catalog shape, load all four datasets, check unique session IDs and initial history/revision state, validate every template, and execute every template through the real CORE job path. Sample/catalog/template coverage passed exact-target run [`49943588652`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/49943588652) on CORE SHA `04baa4c029681ec743ee38fdfe2e236ccc36a9be`; the complete then-current host workspace passed run [`49945190719`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/49945190719) on SHA `397f9bfb052d7c9ab7f4c247b74365e199d5f16c`. The latest exact-target run [`50002132004`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50002132004) on CORE SHA `28d0053120b5014975ffb1c2641c45f9f00669f3` passed `core-integration` (rustfmt, Clippy, workspace tests), `core-contract`, and `core-oracle-ols`; its workspace suite revalidated the four sample loads and all seven templates against the golden fixture, including `validate_request` and actual job execution. APP jobs were skipped for target `core`; these are host results, not Android/JNI/device validation. APP PR #34 merged at `79ea40d34f68ef60e5758f91bc92c1e1a8f949bf` consumes quick templates as editable suggestions and still requires validation/no auto-run. Parquet/SAV/Zsav/DTA/SForge, broader transforms, unimplemented analysis methods, and full C1/C2 acceptance remain open.
