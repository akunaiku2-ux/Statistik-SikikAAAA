//! Fixed-slope analysis of covariance for one categorical factor and scale covariates.
//!
//! The factor test is the partial extra-sum-of-squares F test in the full-rank
//! linear model. Covariates are centered only for adjusted-mean evaluation;
//! the fitted subspace and test are unchanged.

use std::sync::atomic::AtomicBool;

use stat_data::{Dataset, Measure, Value, MAX_FREQUENCY_WEIGHT_TOTAL};
use stat_linalg::Matrix;

use crate::{
    category_at, category_cmp, category_label, check_cancelled, dataset_frequency_weights,
    fit_frequency_weighted_ols, fit_frequency_weighted_ols_cancellable, fit_ols,
    fit_ols_cancellable, numeric_value_at, regularized_incomplete_beta, table_column, EngineError,
    MethodOptionValue, MethodRequest, ResultBlock, ResultWarning, TableBlock, TableCell,
};

struct Observation {
    group: usize,
    outcome: f64,
    covariates: Vec<f64>,
    weight: u64,
}

fn role<'a>(
    request: &'a MethodRequest,
    key: &str,
    minimum: usize,
    maximum: usize,
) -> Result<&'a [String], EngineError> {
    let values = request.roles.get(key).map(Vec::as_slice).unwrap_or(&[]);
    if values.len() < minimum || values.len() > maximum {
        return Err(EngineError::InvalidRequest(format!(
            "role {key} requires between {minimum} and {maximum} column(s)"
        )));
    }
    Ok(values)
}

fn fit(
    design: &Matrix,
    y: &[f64],
    weights: Option<&[Option<u64>]>,
    cancelled: Option<&AtomicBool>,
) -> Result<crate::OlsResult, EngineError> {
    match (weights, cancelled) {
        (Some(weights), Some(cancelled)) => {
            fit_frequency_weighted_ols_cancellable(design, y, weights, true, cancelled)
        }
        (Some(weights), None) => fit_frequency_weighted_ols(design, y, weights, true),
        (None, Some(cancelled)) => fit_ols_cancellable(design, y, true, cancelled),
        (None, None) => fit_ols(design, y, true),
    }
}

fn f_survival(f: f64, numerator_df: usize, denominator_df: usize) -> f64 {
    let d1 = numerator_df as f64;
    let d2 = denominator_df as f64;
    let x = d2 / (d2 + d1 * f);
    regularized_incomplete_beta(x, d2 * 0.5, d1 * 0.5).clamp(0.0, 1.0)
}

/// Executes fixed-slope ANCOVA with listwise handling and integer frequency weights.
pub(crate) fn run(
    dataset: &Dataset,
    request: &MethodRequest,
    options: &std::collections::BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    let dependent_name = role(request, "dependent", 1, 1)?[0].clone();
    let group_name = role(request, "group", 1, 1)?[0].clone();
    let covariate_names = role(request, "covariates", 1, 64)?.to_vec();
    let mut unique_names = std::collections::BTreeSet::new();
    if !unique_names.insert(dependent_name.clone())
        || !unique_names.insert(group_name.clone())
        || covariate_names
            .iter()
            .any(|name| !unique_names.insert(name.clone()))
    {
        return Err(EngineError::InvalidRequest(
            "dependent, group, and covariates must refer to distinct columns".to_owned(),
        ));
    }
    let dependent = dataset
        .column(&dependent_name)
        .ok_or_else(|| EngineError::ColumnNotFound(dependent_name.clone()))?;
    let group = dataset
        .column(&group_name)
        .ok_or_else(|| EngineError::ColumnNotFound(group_name.clone()))?;
    if group.measure() == Measure::Scale {
        return Err(EngineError::InvalidRequest(format!(
            "group column {group_name} must be nominal or ordinal"
        )));
    }
    let mut covariates = Vec::new();
    for name in &covariate_names {
        let column = dataset
            .column(name)
            .ok_or_else(|| EngineError::ColumnNotFound(name.clone()))?;
        if !matches!(
            column.data_type(),
            stat_data::DataType::F64 | stat_data::DataType::I64
        ) {
            return Err(EngineError::NumericColumnRequired(name.clone()));
        }
        covariates.push(column);
    }
    let na_action = match options.get("na_action") {
        Some(MethodOptionValue::String(value)) if value == "fail" || value == "omit" => {
            value.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "na_action must be either fail or omit".to_owned(),
            ))
        }
    };
    let frequency_weights = dataset_frequency_weights(dataset, cancelled)?;
    let mut levels: Vec<Value> = Vec::new();
    let mut observations = Vec::new();
    observations
        .try_reserve_exact(dataset.row_count())
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut missing = 0usize;
    let mut effective_n = 0u64;
    for row in 0..dataset.row_count() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let weight = match frequency_weights.as_deref() {
            Some(weights) => match weights[row] {
                Some(value) => value,
                None => {
                    missing += 1;
                    continue;
                }
            },
            None => 1,
        };
        if weight == 0 {
            continue;
        }
        let Some(y) = numeric_value_at(dependent, row)? else {
            missing += 1;
            continue;
        };
        let Some(group_value) = category_at(group, row) else {
            missing += 1;
            continue;
        };
        let mut x = Vec::with_capacity(covariates.len());
        let mut complete = true;
        for column in &covariates {
            match numeric_value_at(column, row)? {
                Some(value) => x.push(value),
                None => {
                    complete = false;
                    break;
                }
            }
        }
        if !complete {
            missing += 1;
            continue;
        }
        let group_index = match levels
            .iter()
            .position(|level| category_cmp(level, &group_value).is_eq())
        {
            Some(index) => index,
            None => {
                levels.push(group_value);
                levels.len() - 1
            }
        };
        effective_n = effective_n
            .checked_add(weight)
            .filter(|n| *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
            .ok_or_else(|| {
                EngineError::InvalidRequest("effective ANCOVA N exceeds supported count".to_owned())
            })?;
        observations.push(Observation {
            group: group_index,
            outcome: y,
            covariates: x,
            weight,
        });
    }
    if na_action == "fail" && missing > 0 {
        return Err(EngineError::InvalidRequest(format!(
            "{missing} rows have missing ANCOVA inputs; use na_action=omit to exclude them"
        )));
    }
    if levels.len() < 2 {
        return Err(EngineError::InvalidRequest(
            "ANCOVA requires at least two observed factor levels".to_owned(),
        ));
    }
    if levels.len() > 64 {
        return Err(EngineError::InvalidRequest(
            "ANCOVA supports at most 64 observed factor levels".to_owned(),
        ));
    }
    let n_group_parameters = levels.len() - 1;
    let n_covariates = covariate_names.len();
    let expanded_parameters = (n_group_parameters + n_covariates)
        .checked_add(
            n_group_parameters
                .checked_mul(n_covariates)
                .ok_or(EngineError::AllocationFailed)?,
        )
        .ok_or(EngineError::AllocationFailed)?;
    if expanded_parameters > 512 {
        return Err(EngineError::InvalidRequest(
            "ANCOVA interaction model exceeds the 512-parameter safety bound".to_owned(),
        ));
    }
    let predictors_full = build_design(
        &observations,
        levels.len(),
        n_covariates,
        true,
        false,
        cancelled,
    )?;
    let predictors_reduced = build_design(
        &observations,
        levels.len(),
        n_covariates,
        false,
        false,
        cancelled,
    )?;
    let predictors_interaction = build_design(
        &observations,
        levels.len(),
        n_covariates,
        true,
        true,
        cancelled,
    )?;
    let y: Vec<f64> = observations.iter().map(|row| row.outcome).collect();
    let weights = frequency_weights.as_ref().map(|_| {
        observations
            .iter()
            .map(|row| Some(row.weight))
            .collect::<Vec<_>>()
    });
    let full = fit(&predictors_full, &y, weights.as_deref(), cancelled)?;
    let reduced = fit(&predictors_reduced, &y, weights.as_deref(), cancelled)?;
    let interaction = fit(&predictors_interaction, &y, weights.as_deref(), cancelled)?;
    let error_df = full.df_residual;
    if error_df == 0 || !full.sse.is_finite() || full.sse <= 0.0 {
        return Err(EngineError::InvalidRequest(
            "ANCOVA requires positive residual degrees of freedom and nonzero residual variance"
                .to_owned(),
        ));
    }
    let group_ss = (reduced.sse - full.sse).max(0.0);
    let group_f = (group_ss / n_group_parameters as f64) / (full.sse / error_df as f64);
    if !group_f.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let group_p = f_survival(group_f, n_group_parameters, error_df);
    let partial_eta_squared = group_ss / (group_ss + full.sse);
    let interaction_df = n_group_parameters * n_covariates;
    let interaction_error_df = interaction.df_residual;
    if interaction_error_df == 0 || interaction.sse <= 0.0 {
        return Err(EngineError::InvalidRequest("ANCOVA slope-homogeneity test requires positive interaction-model residual degrees of freedom and variance".to_owned()));
    }
    let interaction_ss = (full.sse - interaction.sse).max(0.0);
    let interaction_f =
        (interaction_ss / interaction_df as f64) / (interaction.sse / interaction_error_df as f64);
    if !interaction_f.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 1 });
    }
    let interaction_p = f_survival(interaction_f, interaction_df, interaction_error_df);
    let factor_rows = vec![vec![
        TableCell::Text(group_name.clone()),
        TableCell::Integer(n_group_parameters),
        TableCell::Integer(error_df),
        TableCell::Number(Some(group_ss)),
        TableCell::Number(Some(group_f)),
        TableCell::Number(Some(group_p)),
        TableCell::Number(Some(partial_eta_squared)),
    ]];
    let slope_rows = vec![vec![
        TableCell::Text(format!("{group_name} × covariates")),
        TableCell::Integer(interaction_df),
        TableCell::Integer(interaction_error_df),
        TableCell::Number(Some(interaction_ss)),
        TableCell::Number(Some(interaction_f)),
        TableCell::Number(Some(interaction_p)),
    ]];
    let mut coefficient_rows = Vec::new();
    let mut terms: Vec<(String, usize)> = vec![("(Intercept)".to_owned(), 0)];
    terms.extend(levels.iter().enumerate().skip(1).map(|(index, value)| {
        (
            format!(
                "{group_name}[{}] vs {}",
                category_label(group, value),
                category_label(group, &levels[0])
            ),
            index,
        )
    }));
    terms.extend(
        covariate_names
            .iter()
            .enumerate()
            .map(|(index, name)| (name.clone(), n_group_parameters + 1 + index)),
    );
    for (term, coefficient_index) in &terms {
        let estimate = full.coefficients[*coefficient_index];
        let standard_error = full.coefficient_standard_errors[*coefficient_index];
        let t = if standard_error > 0.0 {
            estimate / standard_error
        } else {
            f64::NAN
        };
        let p = if t.is_finite() {
            (2.0 * (1.0 - crate::student_t_cdf(t.abs(), error_df as f64))).clamp(0.0, 1.0)
        } else {
            f64::NAN
        };
        coefficient_rows.push(vec![
            TableCell::Text(term.clone()),
            TableCell::Number(Some(estimate)),
            TableCell::Number(standard_error.is_finite().then_some(standard_error)),
            TableCell::Number(t.is_finite().then_some(t)),
            TableCell::Number(Some(error_df as f64)),
            TableCell::Number(p.is_finite().then_some(p)),
        ]);
    }
    let mut weighted_covariate_means = vec![0.0; n_covariates];
    for observation in &observations {
        for (index, value) in observation.covariates.iter().enumerate() {
            weighted_covariate_means[index] += *value * observation.weight as f64;
        }
    }
    for (index, mean) in weighted_covariate_means.iter_mut().enumerate() {
        *mean /= effective_n as f64;
        if !mean.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index });
        }
    }
    let mut adjusted_rows = Vec::with_capacity(levels.len());
    for (group_index, level) in levels.iter().enumerate() {
        let mut estimate = full.coefficients[0];
        if group_index > 0 {
            estimate += full.coefficients[group_index];
        }
        for (j, mean) in weighted_covariate_means.iter().enumerate() {
            estimate += full.coefficients[n_group_parameters + 1 + j] * mean;
        }
        if !estimate.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index: group_index });
        }
        adjusted_rows.push(vec![
            TableCell::Text(category_label(group, level)),
            TableCell::Number(Some(estimate)),
            TableCell::Integer(
                observations
                    .iter()
                    .filter(|row| row.group == group_index)
                    .map(|row| row.weight as usize)
                    .sum(),
            ),
        ]);
    }
    let mut warnings = Vec::new();
    if missing > 0 {
        warnings.push(ResultWarning {
            code: "W_LISTWISE_DELETION".to_owned(),
            message_id: format!("{missing} baris dengan input ANCOVA hilang dikeluarkan."),
            message_en: format!("{missing} rows with missing ANCOVA inputs were omitted."),
        });
    }
    Ok((vec![
        ResultBlock::Table(TableBlock {
            id: "anova.ancova.effect".to_owned(), title: "ANCOVA Factor Effect".to_owned(),
            columns: vec![table_column("effect", "Effect", "text", 0), table_column("df_effect", "df effect", "int", 0), table_column("df_error", "df error", "int", 0), table_column("sum_squares", "Partial SS", "num", 8), table_column("f_statistic", "F", "num", 8), table_column("p_value", "p-value", "p", 8), table_column("partial_eta_squared", "Partial eta squared", "num", 8)],
            rows: factor_rows,
            notes: vec!["The factor test compares the covariate-only reduced model with the full common-slope ANCOVA model.".to_owned(), "Adjusted means are evaluated at the frequency-weighted covariate means. Interpret the common-slope factor effect only when the separate slope-homogeneity test does not indicate interaction.".to_owned()],
        }),
        ResultBlock::Table(TableBlock {
            id: "anova.ancova.slope_homogeneity".to_owned(), title: "Homogeneity of Regression Slopes".to_owned(),
            columns: vec![table_column("effect", "Effect", "text", 0), table_column("df_effect", "df effect", "int", 0), table_column("df_error", "df error", "int", 0), table_column("sum_squares", "Partial SS", "num", 8), table_column("f_statistic", "F", "num", 8), table_column("p_value", "p-value", "p", 8)],
            rows: slope_rows,
            notes: vec!["The test compares the common-slope model with a model containing every group-by-covariate interaction.".to_owned()],
        }),
        ResultBlock::Table(TableBlock {
            id: "anova.ancova.coefficients".to_owned(), title: "ANCOVA Coefficients".to_owned(),
            columns: vec![table_column("term", "Term", "text", 0), table_column("estimate", "Estimate", "num", 8), table_column("standard_error", "SE", "num", 8), table_column("t_statistic", "t", "num", 8), table_column("df", "df", "num", 0), table_column("p_value", "p-value", "p", 8)],
            rows: coefficient_rows,
            notes: vec!["Coefficient tests use the classical homoskedastic OLS covariance estimator.".to_owned()],
        }),
        ResultBlock::Table(TableBlock {
            id: "anova.ancova.adjusted_means".to_owned(), title: "Adjusted Group Means".to_owned(),
            columns: vec![table_column("group", "Group", "text", 0), table_column("adjusted_mean", "Adjusted mean", "num", 8), table_column("n", "N", "int", 0)],
            rows: adjusted_rows,
            notes: vec!["Adjusted means hold all covariates at their analysis-sample weighted means.".to_owned()],
        }),
    ], warnings))
}

fn build_design(
    observations: &[Observation],
    levels: usize,
    n_covariates: usize,
    include_group: bool,
    include_interactions: bool,
    cancelled: Option<&AtomicBool>,
) -> Result<Matrix, EngineError> {
    let group_cols = if include_group { levels - 1 } else { 0 };
    let interaction_cols = if include_interactions {
        group_cols * n_covariates
    } else {
        0
    };
    let n_cols = group_cols + n_covariates + interaction_cols;
    let capacity = observations
        .len()
        .checked_mul(n_cols)
        .ok_or(EngineError::AllocationFailed)?;
    let mut values = Vec::new();
    values
        .try_reserve_exact(capacity)
        .map_err(|_| EngineError::AllocationFailed)?;
    for (row, observation) in observations.iter().enumerate() {
        if row & 255 == 0 {
            check_cancelled(cancelled)?;
        }
        if include_group {
            for level in 1..levels {
                values.push((observation.group == level) as u8 as f64);
            }
        }
        values.extend_from_slice(&observation.covariates);
        if include_interactions {
            for level in 1..levels {
                let group_indicator = (observation.group == level) as u8 as f64;
                for value in &observation.covariates {
                    values.push(group_indicator * value);
                }
            }
        }
    }
    Ok(Matrix::new(observations.len(), n_cols, values)?)
}
