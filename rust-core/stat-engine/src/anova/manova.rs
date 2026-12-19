//! One-way multivariate analysis of variance using Pillai's trace.
//!
//! The residual SSCP matrix must be positive definite. The generalized roots
//! are obtained from the symmetric matrix similar to E⁻¹H, formed with Cholesky
//! solves rather than an explicit covariance inverse.

use std::sync::atomic::AtomicBool;

use stat_data::{Dataset, Measure, Value, MAX_FREQUENCY_WEIGHT_TOTAL};
use stat_linalg::Matrix;

use crate::{
    category_at, category_cmp, check_cancelled, dataset_frequency_weights,
    regularized_incomplete_beta, table_column, EngineError, MethodOptionValue, MethodRequest,
    ResultBlock, ResultWarning, TableBlock, TableCell,
};

struct Observation {
    group: usize,
    outcomes: Vec<f64>,
    weight: u64,
}

fn forward_solve(lower: &Matrix, rhs: &[f64]) -> Result<Vec<f64>, EngineError> {
    let order = lower.rows();
    if lower.cols() != order || rhs.len() != order {
        return Err(EngineError::InvalidRequest(
            "invalid MANOVA Cholesky solve dimensions".to_owned(),
        ));
    }
    let mut solution = vec![0.0; order];
    for row in 0..order {
        let mut value = rhs[row];
        for (col, solved_value) in solution.iter().take(row).enumerate() {
            value -= lower
                .get(row, col)
                .ok_or_else(|| EngineError::InvalidRequest("invalid Cholesky factor".to_owned()))?
                * solved_value;
        }
        let diagonal = lower
            .get(row, row)
            .ok_or_else(|| EngineError::InvalidRequest("invalid Cholesky factor".to_owned()))?;
        if !diagonal.is_finite() || diagonal <= 0.0 {
            return Err(EngineError::InvalidRequest(
                "MANOVA residual Cholesky factor is singular".to_owned(),
            ));
        }
        solution[row] = value / diagonal;
        if !solution[row].is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index: row });
        }
    }
    Ok(solution)
}

fn required_role<'a>(
    request: &'a MethodRequest,
    key: &str,
    min: usize,
    max: usize,
) -> Result<&'a [String], EngineError> {
    let values = request.roles.get(key).map(Vec::as_slice).unwrap_or(&[]);
    if values.len() < min || values.len() > max {
        return Err(EngineError::InvalidRequest(format!(
            "role {key} requires between {min} and {max} columns"
        )));
    }
    Ok(values)
}

/// Executes a one-factor MANOVA with the recommended Pillai-Bartlett trace.
pub(crate) fn run(
    dataset: &Dataset,
    request: &MethodRequest,
    options: &std::collections::BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    let outcome_names = required_role(request, "dependents", 2, 64)?.to_vec();
    let group_name = required_role(request, "group", 1, 1)?[0].clone();
    let mut seen_names = std::collections::BTreeSet::new();
    if outcome_names
        .iter()
        .any(|name| !seen_names.insert(name.clone()))
        || !seen_names.insert(group_name.clone())
    {
        return Err(EngineError::InvalidRequest(
            "MANOVA outcome and group roles must use distinct columns".to_owned(),
        ));
    }
    let group = dataset
        .column(&group_name)
        .ok_or_else(|| EngineError::ColumnNotFound(group_name.clone()))?;
    if group.measure() == Measure::Scale {
        return Err(EngineError::InvalidRequest(format!(
            "group column {group_name} must be nominal or ordinal"
        )));
    }
    let mut outcome_columns = Vec::new();
    for name in &outcome_names {
        let column = dataset
            .column(name)
            .ok_or_else(|| EngineError::ColumnNotFound(name.clone()))?;
        if !matches!(
            column.data_type(),
            stat_data::DataType::F64 | stat_data::DataType::I64
        ) {
            return Err(EngineError::NumericColumnRequired(name.clone()));
        }
        outcome_columns.push(column);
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
    let mut total_n = 0u64;
    for row in 0..dataset.row_count() {
        if row & 255 == 0 {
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
        let Some(group_value) = category_at(group, row) else {
            missing += 1;
            continue;
        };
        let mut y = Vec::with_capacity(outcome_columns.len());
        let mut complete = true;
        for column in &outcome_columns {
            match crate::numeric_value_at(column, row)? {
                Some(value) => y.push(value),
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
        total_n = total_n
            .checked_add(weight)
            .filter(|n| *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
            .ok_or_else(|| {
                EngineError::InvalidRequest("effective MANOVA N exceeds supported count".to_owned())
            })?;
        observations.push(Observation {
            group: group_index,
            outcomes: y,
            weight,
        });
    }
    if na_action == "fail" && missing > 0 {
        return Err(EngineError::InvalidRequest(format!(
            "{missing} rows have missing MANOVA inputs; use na_action=omit to exclude them"
        )));
    }
    if levels.len() < 2 {
        return Err(EngineError::InvalidRequest(
            "MANOVA requires at least two observed factor levels".to_owned(),
        ));
    }
    if levels.len() > 64 {
        return Err(EngineError::InvalidRequest(
            "MANOVA supports at most 64 observed factor levels".to_owned(),
        ));
    }
    let p = outcome_names.len();
    let hypothesis_df = levels.len() - 1;
    let error_df = total_n as usize - levels.len();
    if error_df <= p {
        return Err(EngineError::TooFewObservations {
            observations: total_n as usize,
            parameters: levels.len() + p,
        });
    }
    let mut group_n = vec![0u64; levels.len()];
    let mut group_sums = vec![vec![0.0; p]; levels.len()];
    let mut grand_sums = vec![0.0; p];
    for (row, observation) in observations.iter().enumerate() {
        if row & 255 == 0 {
            check_cancelled(cancelled)?;
        }
        let w = observation.weight as f64;
        group_n[observation.group] += observation.weight;
        for j in 0..p {
            let contribution = w * observation.outcomes[j];
            if !contribution.is_finite() {
                return Err(EngineError::NonFiniteIntermediate { index: j });
            }
            group_sums[observation.group][j] += contribution;
            grand_sums[j] += contribution;
        }
    }
    let grand_mean: Vec<f64> = grand_sums.iter().map(|sum| *sum / total_n as f64).collect();
    let group_means: Vec<Vec<f64>> = group_sums
        .iter()
        .zip(&group_n)
        .map(|(sums, n)| sums.iter().map(|sum| *sum / *n as f64).collect())
        .collect();
    if grand_mean
        .iter()
        .chain(group_means.iter().flatten())
        .any(|value| !value.is_finite())
    {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let mut error = vec![0.0; p * p];
    let mut hypothesis = vec![0.0; p * p];
    for (row, observation) in observations.iter().enumerate() {
        if row & 255 == 0 {
            check_cancelled(cancelled)?;
        }
        let mean = &group_means[observation.group];
        for i in 0..p {
            let di = observation.outcomes[i] - mean[i];
            for j in 0..=i {
                error[i * p + j] +=
                    observation.weight as f64 * di * (observation.outcomes[j] - mean[j]);
            }
        }
    }
    for level in 0..levels.len() {
        for i in 0..p {
            let di = group_means[level][i] - grand_mean[i];
            for j in 0..=i {
                hypothesis[i * p + j] +=
                    group_n[level] as f64 * di * (group_means[level][j] - grand_mean[j]);
            }
        }
    }
    for i in 0..p {
        for j in 0..i {
            error[j * p + i] = error[i * p + j];
            hypothesis[j * p + i] = hypothesis[i * p + j];
        }
    }
    if error
        .iter()
        .chain(&hypothesis)
        .any(|value| !value.is_finite())
    {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let error_matrix = Matrix::new(p, p, error)?;
    let hypothesis_matrix = Matrix::new(p, p, hypothesis)?;
    let cholesky = error_matrix
        .cholesky_decompose()
        .map_err(EngineError::from)?;
    let lower = &cholesky.lower;
    let largest_diagonal = (0..p)
        .map(|index| lower.get(index, index).unwrap_or(0.0).powi(2))
        .fold(0.0_f64, f64::max);
    let smallest_diagonal = (0..p)
        .map(|index| lower.get(index, index).unwrap_or(0.0).powi(2))
        .fold(f64::INFINITY, f64::min);
    if largest_diagonal <= 0.0
        || smallest_diagonal <= 256.0 * f64::EPSILON * p as f64 * largest_diagonal
    {
        return Err(EngineError::InvalidRequest(
            "MANOVA residual SSCP matrix is numerically rank deficient".to_owned(),
        ));
    }
    let mut whitened_left = vec![0.0; p * p];
    for col in 0..p {
        let rhs: Vec<f64> = (0..p)
            .map(|row| hypothesis_matrix.as_slice()[row * p + col])
            .collect();
        let solution = forward_solve(lower, &rhs)?;
        for row in 0..p {
            whitened_left[row * p + col] = solution[row];
        }
    }
    let mut symmetric = vec![0.0; p * p];
    for row in 0..p {
        let rhs: Vec<f64> = (0..p).map(|col| whitened_left[row * p + col]).collect();
        let solution = forward_solve(lower, &rhs)?;
        for col in 0..p {
            symmetric[row * p + col] = solution[col];
        }
    }
    for row in 0..p {
        for col in (row + 1)..p {
            let value = 0.5 * (symmetric[row * p + col] + symmetric[col * p + row]);
            symmetric[row * p + col] = value;
            symmetric[col * p + row] = value;
        }
    }
    let roots = Matrix::new(p, p, symmetric)?
        .eigen_symmetric()
        .map_err(EngineError::from)?
        .values;
    let root_scale = roots
        .iter()
        .fold(1.0_f64, |scale, value| scale.max(value.abs()));
    let mut pillai = 0.0;
    for (index, root) in roots.iter().copied().enumerate() {
        if root < -1e-10 * root_scale {
            return Err(EngineError::NonFiniteIntermediate { index });
        }
        let root = root.max(0.0);
        pillai += root / (1.0 + root);
    }
    let s = p.min(hypothesis_df) as f64;
    let m = (p.abs_diff(hypothesis_df) as f64 - 1.0) * 0.5;
    let n = (error_df as f64 - p as f64 - 1.0) * 0.5;
    let df1 = s * (2.0 * m + s + 1.0);
    let df2 = s * (2.0 * n + s + 1.0);
    if !(s > pillai && df1 > 0.0 && df2 > 0.0) {
        return Err(EngineError::InvalidRequest("MANOVA Pillai F approximation is undefined for this rank or residual degrees of freedom".to_owned()));
    }
    let f = (df2 / df1) * (pillai / (s - pillai));
    if !f.is_finite() || f < 0.0 {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let x = df2 / (df2 + df1 * f);
    let p_value = regularized_incomplete_beta(x, df2 * 0.5, df1 * 0.5).clamp(0.0, 1.0);
    let mut warnings = Vec::new();
    if missing > 0 {
        warnings.push(ResultWarning {
            code: "W_LISTWISE_DELETION".to_owned(),
            message_id: format!("{missing} baris dengan input MANOVA hilang dikeluarkan."),
            message_en: format!("{missing} rows with missing MANOVA inputs were omitted."),
        });
    }
    Ok((vec![ResultBlock::Table(TableBlock {
        id: "anova.manova.pillai".to_owned(), title: "One-Way MANOVA (Pillai-Bartlett)".to_owned(),
        columns: vec![table_column("effect", "Effect", "text", 0), table_column("pillai_trace", "Pillai trace", "num", 8), table_column("approx_f", "Approx. F", "num", 8), table_column("df_effect", "df effect", "num", 0), table_column("df_error", "df error", "num", 0), table_column("p_value", "p-value", "p", 8), table_column("n", "N", "int", 0)],
        rows: vec![vec![
            TableCell::Text(group_name), TableCell::Number(Some(pillai)), TableCell::Number(Some(f)),
            TableCell::Number(Some(df1)), TableCell::Number(Some(df2)), TableCell::Number(Some(p_value)),
            TableCell::Integer(total_n as usize),
        ]],
        notes: vec![
            "The omnibus test compares group mean vectors using Pillai-Bartlett trace and Rao's approximate F transformation.".to_owned(),
            "The residual SSCP matrix must be positive definite; singular outcomes are rejected rather than regularized silently.".to_owned(),
            format!("Responses: {}.", outcome_names.join(", ")),
        ],
    })], warnings))
}
