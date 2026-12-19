use std::sync::atomic::AtomicBool;

use stat_data::{Dataset, Measure};

use super::{
    check_cancelled, numeric_value_at, sort_f64_cancellable, standard_normal_survival, EngineError,
    MethodOptionValue, MethodRequest, ResultBlock, ResultWarning, TableBlock, TableCell,
};

const MIN_ANDERSON_DARLING_OBSERVATIONS: usize = 8;

/// Stephens' adjusted Anderson-Darling normality test for estimated mean and SD.
pub(super) fn run_anderson_darling(
    dataset: &Dataset,
    request: &MethodRequest,
    options: &std::collections::BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    check_cancelled(cancelled)?;
    if dataset.info().weight_col.is_some() {
        return Err(EngineError::InvalidRequest(
            "Anderson-Darling normality calibration assumes unweighted independent observations"
                .to_owned(),
        ));
    }
    let na_action = match options.get("na_action") {
        Some(MethodOptionValue::String(action)) if action == "fail" || action == "omit" => {
            action.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "na_action must be either fail or omit".to_owned(),
            ));
        }
    };
    let names = request.roles.get("variables").ok_or_else(|| {
        EngineError::InvalidRequest("required role variables is missing".to_owned())
    })?;
    if names.is_empty() {
        return Err(EngineError::InvalidRequest(
            "Anderson-Darling requires at least one variable".to_owned(),
        ));
    }
    let mut rows = Vec::new();
    rows.try_reserve_exact(names.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut warnings = Vec::new();
    for name in names {
        check_cancelled(cancelled)?;
        let column = dataset
            .column(name)
            .ok_or_else(|| EngineError::ColumnNotFound(name.clone()))?;
        if column.measure() != Measure::Scale {
            return Err(EngineError::InvalidRequest(format!(
                "Anderson-Darling requires a scale-measured numeric variable; {name} is {:?}",
                column.measure()
            )));
        }
        let mut sample = Vec::new();
        sample
            .try_reserve_exact(column.data().len())
            .map_err(|_| EngineError::AllocationFailed)?;
        let mut missing = 0usize;
        for row in 0..column.data().len() {
            if row & 1023 == 0 {
                check_cancelled(cancelled)?;
            }
            match numeric_value_at(column, row)? {
                Some(value) => sample.push(value),
                None => missing = missing.saturating_add(1),
            }
        }
        if na_action == "fail" && missing > 0 {
            return Err(EngineError::InvalidRequest(format!(
                "column {name} contains {missing} missing cases; use na_action=omit to exclude them"
            )));
        }
        if sample.len() < MIN_ANDERSON_DARLING_OBSERVATIONS {
            return Err(EngineError::InvalidRequest(format!(
                "Anderson-Darling requires at least {MIN_ANDERSON_DARLING_OBSERVATIONS} valid observations for {name}"
            )));
        }
        let statistic = anderson_darling_normal_statistic(&mut sample, cancelled)?;
        let p_value = stephens_normal_p_value(statistic)?;
        rows.push(vec![
            TableCell::Text(name.clone()),
            TableCell::Integer(sample.len()),
            TableCell::Integer(missing),
            TableCell::Number(Some(statistic)),
            TableCell::Number(Some(p_value)),
        ]);
        if missing > 0 {
            warnings.push(ResultWarning {
                code: "W_MISSING_OMITTED".to_owned(),
                message_id: format!("{missing} baris hilang pada {name} dikeluarkan dari uji."),
                message_en: format!("{missing} missing rows in {name} were omitted from the test."),
            });
        }
    }
    check_cancelled(cancelled)?;
    Ok((
        vec![ResultBlock::Table(TableBlock {
            id: "general.assumptions.anderson_darling".to_owned(),
            title: "Anderson-Darling normality test".to_owned(),
            columns: vec![
                super::table_column("variable", "Variable", "text", 0),
                super::table_column("n", "N", "int", 0),
                super::table_column("missing", "Missing", "int", 0),
                super::table_column("statistic", "A-squared adjusted", "num", 8),
                super::table_column("p_value", "p-value", "p", 6),
            ],
            rows,
            notes: vec![
                "The statistic uses the normal distribution with mean and sample standard deviation estimated from the tested observations; it is the finite-sample Stephens adjustment of the Anderson-Darling empirical-distribution-function statistic.".to_owned(),
                "P-values use Stephens' piecewise approximation for the adjusted statistic. They are approximate, intended for continuous independent observations, and should not be interpreted as proof of normality when the null is not rejected.".to_owned(),
                "Active frequency weights are not supported because the reference calibration assumes independent unweighted observations.".to_owned(),
            ],
        })],
        warnings,
    ))
}

fn anderson_darling_normal_statistic(
    sample: &mut [f64],
    cancelled: Option<&AtomicBool>,
) -> Result<f64, EngineError> {
    sort_f64_cancellable(sample, cancelled)?;
    let scale = sample
        .iter()
        .map(|value| value.abs())
        .fold(0.0_f64, f64::max);
    if scale == 0.0 || !scale.is_finite() {
        return Err(EngineError::InvalidRequest(
            "Anderson-Darling is undefined for a constant sample".to_owned(),
        ));
    }
    let mut mean = 0.0;
    for (index, value) in sample.iter().enumerate() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        mean += (*value / scale - mean) / (index + 1) as f64;
    }
    let mut sum_squares = 0.0;
    let mut correction = 0.0;
    for (index, value) in sample.iter().enumerate() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let deviation = *value / scale - mean;
        let term = deviation * deviation - correction;
        let next = sum_squares + term;
        correction = (next - sum_squares) - term;
        sum_squares = next;
    }
    let n = sample.len();
    let sample_sd = (sum_squares / (n - 1) as f64).sqrt();
    if !sample_sd.is_finite() || sample_sd <= 0.0 {
        return Err(EngineError::InvalidRequest(
            "Anderson-Darling is undefined for a constant or numerically degenerate sample"
                .to_owned(),
        ));
    }
    let mut z = Vec::new();
    z.try_reserve_exact(n)
        .map_err(|_| EngineError::AllocationFailed)?;
    for (index, value) in sample.iter().enumerate() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        z.push((*value / scale - mean) / sample_sd);
    }
    let n_f64 = n as f64;
    let mut weighted_log_sum = 0.0;
    let mut sum_correction = 0.0;
    for index in 0..n {
        if index & 255 == 0 {
            check_cancelled(cancelled)?;
        }
        let lower_log_cdf = log_standard_normal_survival(-z[index])?;
        let upper_log_survival = log_standard_normal_survival(z[n - 1 - index])?;
        let term =
            (2 * index + 1) as f64 / n_f64 * (lower_log_cdf + upper_log_survival) - sum_correction;
        let next = weighted_log_sum + term;
        sum_correction = (next - weighted_log_sum) - term;
        weighted_log_sum = next;
    }
    let raw = -(n_f64 + weighted_log_sum);
    let adjusted = raw * (1.0 + 0.75 / n_f64 + 2.25 / (n_f64 * n_f64));
    if !adjusted.is_finite() || adjusted < -1e-10 {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    Ok(adjusted.max(0.0))
}

fn log_standard_normal_survival(z: f64) -> Result<f64, EngineError> {
    if !z.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    if z >= 8.0 {
        let inverse_square = 1.0 / (z * z);
        let mills = 1.0 - inverse_square + 3.0 * inverse_square.powi(2)
            - 15.0 * inverse_square.powi(3)
            + 105.0 * inverse_square.powi(4);
        let log_tail =
            -0.5 * z * z - 0.5 * (2.0 * std::f64::consts::PI).ln() - z.ln() + mills.ln();
        return log_tail
            .is_finite()
            .then_some(log_tail)
            .ok_or(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let survival = standard_normal_survival(z)?;
    if survival > 0.0 && survival.is_finite() {
        Ok(survival.ln())
    } else {
        Err(EngineError::NonFiniteIntermediate { index: 0 })
    }
}

fn stephens_normal_p_value(adjusted_statistic: f64) -> Result<f64, EngineError> {
    if !adjusted_statistic.is_finite() || adjusted_statistic < 0.0 {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let a = adjusted_statistic;
    let p = if a < 0.2 {
        1.0 - (-13.436 + 101.14 * a - 223.73 * a * a).exp()
    } else if a < 0.34 {
        1.0 - (-8.318 + 42.796 * a - 59.938 * a * a).exp()
    } else if a < 0.6 {
        (0.9177 - 4.279 * a - 1.38 * a * a).exp()
    } else {
        (1.2937 - 5.709 * a + 0.0186 * a * a).exp()
    };
    if !p.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 1 });
    }
    Ok(p.clamp(0.0, 1.0))
}
