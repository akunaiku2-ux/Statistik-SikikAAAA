# ADR CORE-0019: actionable `validate_request` issues (Charter A.7.5)

- **Date:** 2026-12-19 (UTC)
- **Status:** accepted, implementation in PR
- **Owner:** CORE

## Context

A.7.5 freezes the shape `{ok, issues:[{severity, slot, column, code, message_id, message_en, fix}]}` and names example repairs (`make_dummies`, `drop_zero_variance_column`, `change_measure`, `drop_missing_rows`, `enable_ridge`, `log_transform`, `difference_series`). The bridge returned that shape but stopped at the first structural problem and always serialized `fix: null`, so a client had to guess how to repair the request and could only discover problems one at a time.

The guard also had no notion of the selected data: a constant column, a column with missing values, or an entirely missing column reached the estimator and failed there as an engine error rather than as a pre-flight explanation.

## Decision

1. **Collect instead of fail fast.** `collect_role_issues` walks every role slot, every selected column, and every option and appends one issue per problem. Ordering stays deterministic: unknown role slots first, then descriptor slot order, then option keys. Existing codes, messages, slot/column values, and single-error behaviour are preserved, so consumers that read `issues[0]` keep working.
2. **Severity decides `ok`.** `ok` is true when no `error`-severity issue exists. Warnings describe consequences the client may accept; they never make a runnable request look broken.
3. **Only decidable repairs are offered.** A fix is emitted only when the dataset is sufficient to name it:
   - a numeric slot receiving a text or boolean column offers `make_dummies` with `payload.column`;
   - a column whose data type is acceptable but whose measure is not offers `change_measure` with `payload.{column,current_measure,suggested_measure}`;
   - a column that stays constant offers `drop_zero_variance_column` with `payload.column`;
   - a partially missing column offers `drop_missing_rows` with `payload.{column,missing_count}`.
   Estimator-specific advice (`enable_ridge`, `log_transform`, `difference_series`) is deliberately absent: the guard cannot know whether it is appropriate, and inventing it would be a fabricated suggestion.
4. **Data diagnostics run only after a structurally valid request.** When structural errors exist the response stays a list of structural errors; mixing in data warnings would bury the repair that matters.
5. **Missing means system-missing plus user-missing.** `Column::user_missing` values are treated as missing, matching the analysis view. Diagnostics describe the stored dataset, not an active case filter; the filter is a client-side analysis scope and a filtered view would make the same request validate differently over time.
6. **An entirely missing column is an error.** No estimator can use it, so it is reported with `E_NOT_ENOUGH_OBS` and no repair rather than a warning that invites a wasted run.
7. **Planned methods keep returning `E_METHOD_NOT_IMPLEMENTED`.** Describing data problems for a method that cannot run would move the guard into territory the delegated A.8 track owns (ADR `CORE-0018`).

## Consequences

- The response can contain several issues and new severities; clients that assumed exactly one error issue must iterate. The implemented `fix` object is additive to the frozen v1 shape.
- Issue `code` values are existing A.7.6 codes (`E_INVALID_REQUEST`, `E_ZERO_VARIANCE`, `E_NOT_ENOUGH_OBS`). No new code was introduced, so no registry amendment is needed.
- One existing test asserted `fix: null` for an incompatible text column; it now asserts the `make_dummies` repair. Five new tests cover multi-issue collection, warnings that keep `ok` true, the all-missing error, the measurement-change repair, and user-missing handling.
- The guard still says nothing about statistical assumptions (normality, homoscedasticity, rank deficiency). Those need estimator-specific diagnostics and belong with the method track.
