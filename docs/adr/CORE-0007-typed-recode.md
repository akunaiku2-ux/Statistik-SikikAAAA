# CORE-0007: Typed, append-only `recode`

- **Status:** implemented and validated by exact-target host run [`50024244117`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50024244117) on CORE SHA `b6c9373a8fd02fdb6bb86269f61e857448aec661`.
- **Date:** 2026-12-16 UTC.
- **Scope:** one bounded `dataset_apply` recode subset. It is not a general transformation language and does not complete C1/C2.
- **Related contract:** `docs/adr/CORE-0003-dataset-mutation-history.md`, `docs/requests/from-core/20261216-to-app-dataset-operation-contract.md`, and `rust-core/stat-ffi/tests/fixtures/dataset-operation-fix-contract.json`.

## Decision

Implement recode as an append-only mapping from one existing source column into a uniquely named output column. The strict request shape is:

```json
{"op":"recode","column":"group","new_column":"group_code","target_type":"i64","rules":[{"from":"Control","to":0},{"from":"Treatment","to":1}],"otherwise":"missing"}
```

Only the fields shown above are accepted. `column`, `new_column`, `target_type`, and `otherwise` are required strings; `rules` is required and must contain 1–256 rule objects. `new_column` must be nonblank and unique. `target_type` is exactly one of `f64`, `i64`, `str`, `bool`, `date`, or `datetime`. There is no implicit coercion: every `from` value must match the source storage type and every non-null `to` value must match the selected target type. `f64` JSON values must be finite; `i64` and `datetime` use integer JSON values, and `date` uses an integer day count within the `i32` storage range.

Each rule has exactly `from` and `to`. `from` is non-null, and duplicate `from` values reject the request; `+0.0` and `-0.0` are considered the same `f64` key. A rule with `to: null` explicitly produces system-missing. Source system-missing cells always remain system-missing and cannot be selected by a rule. A user-missing code is an observed typed value and may be explicitly mapped.

`otherwise` is required and is exactly `missing` or `keep`:

- `missing` makes every unmatched observed value system-missing.
- `keep` copies every unmatched value, but is valid only when source and target storage types match. Unmatched user-missing codes are copied with their user-missing metadata. If a user-missing code has an explicit rule, that source code is removed from the output user-missing set and the rule's target (including `null`) is used.

No column label, value labels, measure, or other metadata is inferred from the source. The new column receives `Column::new`'s default measure for its target storage type and no value labels; user-missing metadata is copied only for the unmapped `keep` fallback described above.

The output is built and validated before mutation, then appended as one `DatasetOperation::AddColumn` history action. Successful apply, undo, and redo use the existing monotonic revision counter; undo removes the column and redo restores it. Invalid fields, typed values, duplicate rules, unsupported target types, invalid fallbacks, name collisions, and rule-limit violations fail before mutation. The operation does not alter source rows or metadata.

## Alternatives considered

- **Overwrite the source column:** rejected; an append-only result preserves the original and reuses the existing reversible `AddColumn` patch.
- **Coerce strings/numbers/dates implicitly:** rejected; ambiguous parsing would undermine exact, portable recodes. Callers must supply values in the declared storage types.
- **Use source-missing metadata as implicit `otherwise` behavior:** rejected; callers must choose `missing` or `keep`. A system-missing source cell remains missing regardless of fallback.
- **Implement arbitrary recode expressions, interval rules, filtering, splitting, weighting, and dummy generation together:** rejected in favor of a bounded, typed rule table. Case filtering, Split Group, dummy generation, and Weight Cases are separate bounded operations specified in `docs/adr/CORE-0008-typed-case-filter.md`, `docs/adr/CORE-0010-split-group.md`, `docs/adr/CORE-0009-typed-dummy-columns.md`, and `docs/adr/CORE-0012-frequency-weights.md`. Weight Cases passed exact-target CORE validation in run [`50083017079`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50083017079); broader recode semantics remain follow-up work.

## Regression coverage

The FFI tests cover all six target storage types and typed source matching across all six source types, including signed-zero `f64` matching. They also check default output metadata, `missing`/`keep`, unmapped and explicitly mapped user-missing codes, explicit `to: null`, system missing, duplicate/empty/over-limit rules, the accepted 256-rule boundary, strict field/type/fallback/name rejection, atomic failure, and append/undo/redo. The operation fixture records recode at revision 8, with rename/drop following at revisions 9 and 10.

## Validation

Exact-target host run [`50024244117`](https://github.com/akunaiku2-ux/Statistik-SikikAAAA/actions/runs/50024244117) tested CORE SHA `b6c9373a8fd02fdb6bb86269f61e857448aec661`. `core-integration` passed rustfmt, Clippy, and the full Rust workspace test suite; `core-contract` and `core-oracle-ols` also passed. Earlier candidate runs exposed two incorrect assertions about revision-bearing row windows and `DatasetInfo.n_missing`, followed by rustfmt-only failures; those were corrected before this passing run. APP jobs were skipped for target `core`. This is host-only evidence: it does not establish Android, JNI, device, native ABI, exact-current Cargo metadata/SPDX/cargo-deny, or release-license validation.
