use std::sync::atomic::AtomicBool;

use stat_data::{Dataset, Measure};

use super::{
    check_cancelled, numeric_value_at, sort_f64_cancellable, standard_normal_survival, EngineError,
    MethodOptionValue, MethodRequest, ResultBlock, ResultWarning, TableBlock, TableCell,
};
use crate::lilliefors_critical_values::{ASYMPTOTIC_COEFFICIENTS, CRITICAL_VALUES, PERCENTILES};

const MIN_LILLIEFORS_OBSERVATIONS: usize = 4;

/// Applies the normal Lilliefors test with parameters estimated from each sample.
pub(super) fn run_lilliefors(
    dataset: &Dataset,
    request: &MethodRequest,
    options_effective: &std::collections::BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    check_cancelled(cancelled)?;
    if dataset.info().weight_col.is_some() {
        return Err(EngineError::InvalidRequest(
            "Lilliefors calibration assumes unweighted independent observations; disable active case weights".to_owned(),
        ));
    }

    let na_action = match options_effective.get("na_action") {
        Some(MethodOptionValue::String(action)) if action == "fail" || action == "omit" => {
            action.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "na_action must be either fail or omit".to_owned(),
            ))
        }
    };
    let variables = request.roles.get("variables").ok_or_else(|| {
        EngineError::InvalidRequest("required role variables is missing".to_owned())
    })?;
    let mut rows = Vec::new();
    rows.try_reserve_exact(variables.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut warnings = Vec::new();

    for name in variables {
        check_cancelled(cancelled)?;
        let column = dataset
            .column(name)
            .ok_or_else(|| EngineError::ColumnNotFound(name.clone()))?;
        if column.measure() != Measure::Scale {
            return Err(EngineError::InvalidRequest(format!(
                "Lilliefors requires a scale-measured numeric variable; {name} is {:?}",
                column.measure()
            )));
        }
        let mut values = Vec::new();
        values
            .try_reserve_exact(column.data().len())
            .map_err(|_| EngineError::AllocationFailed)?;
        let mut missing = 0_usize;
        for row in 0..column.data().len() {
            if row & 1023 == 0 {
                check_cancelled(cancelled)?;
            }
            match numeric_value_at(column, row)? {
                Some(value) => values.push(value),
                None => missing = missing.saturating_add(1),
            }
        }
        if na_action == "fail" && missing > 0 {
            return Err(EngineError::InvalidRequest(format!(
                "column {name} contains {missing} missing cases; use na_action=omit to exclude them"
            )));
        }
        if values.len() < MIN_LILLIEFORS_OBSERVATIONS {
            return Err(EngineError::InvalidRequest(format!(
                "Lilliefors requires at least {MIN_LILLIEFORS_OBSERVATIONS} valid observations for {name}"
            )));
        }
        let statistic = lilliefors_statistic(&mut values, cancelled)?;
        let p_value = lilliefors_p_value(statistic, values.len())?;
        rows.push(vec![
            TableCell::Text(name.clone()),
            TableCell::Integer(values.len()),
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
            id: "general.assumptions.ks_lilliefors".to_owned(),
            title: "Lilliefors normality test".to_owned(),
            columns: vec![
                super::table_column("variable", "Variable", "text", 0),
                super::table_column("n", "N", "int", 0),
                super::table_column("missing", "Missing", "int", 0),
                super::table_column("statistic", "D", "num", 10),
                super::table_column("p_value", "p-value", "p", 6),
            ],
            rows,
            notes: vec![
                "The two-sided KS distance is calibrated for a normal distribution whose mean and sample SD are estimated from these observations; ordinary fully-specified KS critical values are not used.".to_owned(),
                "P-values are interpolated from Monte Carlo critical-value quantiles. The table covers upper-tail probabilities 0.001 to 0.99; values outside that grid are bounded at its endpoints. For n above 1,600, published asymptotic critical-value coefficients are used.".to_owned(),
                "This classical test is sensitive to outliers and does not prove normality when it fails to reject. Active frequency weights are not supported by the continuous-sample calibration.".to_owned(),
            ],
        })],
        warnings,
    ))
}

fn lilliefors_statistic(
    values: &mut [f64],
    cancelled: Option<&AtomicBool>,
) -> Result<f64, EngineError> {
    sort_f64_cancellable(values, cancelled)?;
    let scale = values
        .iter()
        .map(|value| value.abs())
        .fold(0.0_f64, f64::max);
    if scale == 0.0 {
        return Err(EngineError::InvalidRequest(
            "Lilliefors is undefined for a constant sample".to_owned(),
        ));
    }

    let n = values.len();
    let mut mean = 0.0_f64;
    for (index, value) in values.iter().enumerate() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let scaled = *value / scale;
        mean += (scaled - mean) / (index + 1) as f64;
    }
    let mut sum = 0.0_f64;
    let mut correction = 0.0_f64;
    for (index, value) in values.iter().enumerate() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let deviation = *value / scale - mean;
        let term = deviation * deviation - correction;
        let next = sum + term;
        correction = (next - sum) - term;
        sum = next;
    }
    let sample_sd = (sum / (n - 1) as f64).sqrt();
    if !sample_sd.is_finite() || sample_sd <= 0.0 {
        return Err(EngineError::InvalidRequest(
            "Lilliefors is undefined for a constant or numerically degenerate sample".to_owned(),
        ));
    }

    let n_f64 = n as f64;
    let mut distance = 0.0_f64;
    for (index, value) in values.iter().enumerate() {
        if index & 255 == 0 {
            check_cancelled(cancelled)?;
        }
        let z = (*value / scale - mean) / sample_sd;
        let fitted_cdf = standard_normal_survival(-z)?;
        let left_ecdf = index as f64 / n_f64;
        let right_ecdf = (index + 1) as f64 / n_f64;
        distance = distance
            .max((right_ecdf - fitted_cdf).max(0.0))
            .max((fitted_cdf - left_ecdf).max(0.0));
    }
    if !distance.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    Ok(distance)
}

fn lilliefors_p_value(statistic: f64, sample_size: usize) -> Result<f64, EngineError> {
    if !statistic.is_finite() || sample_size < MIN_LILLIEFORS_OBSERVATIONS {
        return Err(EngineError::InvalidRequest(
            "Lilliefors statistic and sample size must be finite and valid".to_owned(),
        ));
    }
    let sample_size = u64::try_from(sample_size).map_err(|_| {
        EngineError::InvalidRequest("Lilliefors sample size exceeds the supported range".to_owned())
    })?;
    let critical = critical_values_for_size(sample_size);
    let lower_p = 1.0 - PERCENTILES[PERCENTILES.len() - 1] / 100.0;
    let upper_p = 1.0 - PERCENTILES[0] / 100.0;
    if statistic <= critical[0] {
        return Ok(upper_p);
    }
    if statistic >= critical[critical.len() - 1] {
        return Ok(lower_p);
    }

    for index in 0..critical.len() - 1 {
        if statistic <= critical[index + 1] {
            let width = critical[index + 1] - critical[index];
            if width <= 0.0 || !width.is_finite() {
                return Err(EngineError::NonFiniteIntermediate { index });
            }
            let fraction = (statistic - critical[index]) / width;
            let p_left = 1.0 - PERCENTILES[index] / 100.0;
            let p_right = 1.0 - PERCENTILES[index + 1] / 100.0;
            return Ok((p_left + fraction * (p_right - p_left)).clamp(lower_p, upper_p));
        }
    }
    Err(EngineError::NonFiniteIntermediate {
        index: critical.len(),
    })
}

fn critical_values_for_size(sample_size: u64) -> [f64; 14] {
    if sample_size > CRITICAL_VALUES[CRITICAL_VALUES.len() - 1].0 {
        return std::array::from_fn(|index| {
            let log_n = (sample_size as f64).ln();
            let [intercept, linear, quadratic] = ASYMPTOTIC_COEFFICIENTS[index];
            (intercept + linear * log_n + quadratic * log_n * log_n).exp()
        });
    }
    let mut upper = 0;
    while upper < CRITICAL_VALUES.len() && CRITICAL_VALUES[upper].0 < sample_size {
        upper += 1;
    }
    if upper == 0 {
        return CRITICAL_VALUES[0].1;
    }
    if CRITICAL_VALUES[upper].0 == sample_size {
        return CRITICAL_VALUES[upper].1;
    }
    let (lower_n, lower_values) = CRITICAL_VALUES[upper - 1];
    let (upper_n, upper_values) = CRITICAL_VALUES[upper];
    let fraction = ((sample_size as f64).ln() - (lower_n as f64).ln())
        / ((upper_n as f64).ln() - (lower_n as f64).ln());
    std::array::from_fn(|index| {
        lower_values[index] + fraction * (upper_values[index] - lower_values[index])
    })
}

#[cfg(test)]
mod tests {
    use stat_data::{Column, ColumnData, Dataset, DatasetHistory, DatasetOperation};

    use crate::{CompatibilityProfile, MethodOptionValue, MethodRequest, ResultBlock, TableCell};

    use super::{lilliefors_p_value, lilliefors_statistic, run_lilliefors};

    fn dataset(values: Vec<Option<f64>>) -> Dataset {
        let n = values.len();
        let column = Column::new("x", ColumnData::F64(values)).unwrap();
        Dataset::new("lilliefors.test", "Lilliefors test data", n, vec![column]).unwrap()
    }

    fn request(
        dataset: &Dataset,
    ) -> (
        MethodRequest,
        std::collections::BTreeMap<String, MethodOptionValue>,
    ) {
        let mut request = MethodRequest::new(
            "general.assumptions.ks_lilliefors",
            dataset.dataset_id(),
            CompatibilityProfile::Neutral,
        );
        request
            .roles
            .insert("variables".to_owned(), vec!["x".to_owned()]);
        let mut options = std::collections::BTreeMap::new();
        options.insert(
            "na_action".to_owned(),
            MethodOptionValue::String("omit".to_owned()),
        );
        (request, options)
    }

    #[test]
    fn lilliefors_uses_published_critical_quantile_and_monotone_tail() {
        let p = lilliefors_p_value(0.15878307, 30).unwrap();
        assert!((p - 0.05).abs() < 1.0e-7);
        assert!(lilliefors_p_value(0.20, 30).unwrap() < p);
        assert!(lilliefors_p_value(0.10, 30).unwrap() > p);
        assert_eq!(lilliefors_p_value(0.0, 30).unwrap(), 0.99);
        assert!((lilliefors_p_value(1.0, 30).unwrap() - 0.001).abs() < 1.0e-12);
    }

    #[test]
    fn lilliefors_statistic_is_invariant_to_positive_affine_rescaling() {
        let first = vec![-2.0, -1.0, -0.5, 0.2, 0.7, 1.4, 2.8, 3.1];
        let transformed = first
            .iter()
            .map(|value| value * 1.0e8 + 1.0e9)
            .collect::<Vec<_>>();
        let mut first = first;
        let mut transformed = transformed;
        let d1 = lilliefors_statistic(&mut first, None).unwrap();
        let d2 = lilliefors_statistic(&mut transformed, None).unwrap();
        assert!((d1 - d2).abs() < 1.0e-10, "{d1} != {d2}");
    }

    #[test]
    fn lilliefors_dispatch_reports_missing_cases_and_result_shape() {
        let dataset = dataset(vec![
            Some(-1.0),
            Some(-0.2),
            None,
            Some(0.4),
            Some(1.3),
            Some(2.1),
        ]);
        let (request, options) = request(&dataset);
        let (blocks, warnings) = run_lilliefors(&dataset, &request, &options, None).unwrap();
        assert_eq!(warnings.len(), 1);
        let ResultBlock::Table(table) = &blocks[0] else {
            panic!("Lilliefors returned a non-table result");
        };
        assert_eq!(table.rows[0][1], TableCell::Integer(5));
        assert_eq!(table.rows[0][2], TableCell::Integer(1));
        assert!(
            matches!(table.rows[0][4], TableCell::Number(Some(value)) if (0.0..=1.0).contains(&value))
        );
    }

    #[test]
    fn lilliefors_fail_policy_and_active_frequency_weights_are_rejected() {
        let missing = dataset(vec![Some(1.0), Some(2.0), None, Some(4.0), Some(5.0)]);
        let (missing_request, mut options) = request(&missing);
        options.insert(
            "na_action".to_owned(),
            MethodOptionValue::String("fail".to_owned()),
        );
        assert!(run_lilliefors(&missing, &missing_request, &options, None).is_err());

        let values = Column::new(
            "x",
            ColumnData::F64(vec![Some(1.0), Some(2.0), Some(3.0), Some(4.0)]),
        )
        .unwrap();
        let weights = Column::new(
            "w",
            ColumnData::I64(vec![Some(1), Some(2), Some(1), Some(1)]),
        )
        .unwrap();
        let weighted = Dataset::new(
            "lilliefors.weighted",
            "Weighted",
            4,
            vec![values, weights],
        )
        .unwrap();
        let mut history = DatasetHistory::new(weighted);
        history
            .apply(DatasetOperation::SetWeightColumn {
                column: Some("w".to_owned()),
            })
            .unwrap();
        let weighted = history.current_dataset();
        let (weighted_request, weighted_options) = request(weighted);
        assert!(run_lilliefors(weighted, &weighted_request, &weighted_options, None).is_err());
    }

    #[test]
    fn lilliefors_returns_cooperative_cancellation_without_partial_result() {
        let dataset = dataset(vec![Some(1.0), Some(2.0), Some(3.0), Some(4.0)]);
        let (request, options) = request(&dataset);
        let cancelled = std::sync::atomic::AtomicBool::new(false);
        cancelled.store(true, std::sync::atomic::Ordering::Relaxed);
        assert!(run_lilliefors(&dataset, &request, &options, Some(&cancelled)).is_err());
    }

    #[test]
    fn lilliefors_rejects_constant_or_too_small_samples() {
        let constant = dataset(vec![Some(2.0), Some(2.0), Some(2.0), Some(2.0)]);
        let (constant_request, constant_options) = request(&constant);
        assert!(run_lilliefors(&constant, &constant_request, &constant_options, None).is_err());
        let small = dataset(vec![Some(1.0), Some(2.0), Some(3.0)]);
        let (small_request, small_options) = request(&small);
        assert!(run_lilliefors(&small, &small_request, &small_options, None).is_err());
    }
}
