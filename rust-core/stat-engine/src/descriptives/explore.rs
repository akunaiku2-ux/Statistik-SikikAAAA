//! Engine execution for `general.descriptives.explore`.

use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;

use stat_data::{Dataset, MAX_FREQUENCY_WEIGHT_TOTAL};

use super::super::{
    check_cancelled, dataset_frequency_weights, frequency_order_statistic,
    frequency_quantile_type7, inverse_standard_normal, numeric_value_at,
    sort_frequency_values_cancellable, ChartAxis, ChartBlock, ChartSeries, EngineError,
    MethodOptionValue, MethodRequest, ResultBlock,
};
use super::summary::run_summary;

const MAX_EXPLORE_CHART_POINTS: usize = 512;

pub(crate) fn run_explore(
    dataset: &Dataset,
    request: &MethodRequest,
    options_effective: &BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<Vec<ResultBlock>, EngineError> {
    let variables = request.roles.get("variables").ok_or_else(|| {
        EngineError::InvalidRequest("required role variables is missing".to_owned())
    })?;
    let mut blocks = run_summary(dataset, request, cancelled)?;
    if let Some(ResultBlock::Table(summary_table)) = blocks.first_mut() {
        summary_table.id = "descriptives.explore".to_owned();
        summary_table.title = "Exploratory Descriptive Statistics".to_owned();
        for column in &mut summary_table.columns {
            column.key = match column.key.as_str() {
                "excess_kurtosis" => "kurtosis".to_owned(),
                "standard_error_skewness" => "skewness_standard_error".to_owned(),
                "standard_error_excess_kurtosis" => "kurtosis_standard_error".to_owned(),
                "mean_ci_95_lower" => "mean_ci95_low".to_owned(),
                "mean_ci_95_upper" => "mean_ci95_high".to_owned(),
                key => key.to_owned(),
            };
        }
        summary_table.notes.push(
            "Distribution graphics accompany this table: equal-width histogram and normal Q-Q plot for each selected variable."
                .to_owned(),
        );
    }
    let frequency_weights = dataset_frequency_weights(dataset, cancelled)?;
    let bins = match options_effective.get("histogram_bins") {
        Some(MethodOptionValue::Integer(bins)) => usize::try_from(*bins)
            .map_err(|_| EngineError::InvalidRequest("invalid histogram_bins".to_owned()))?,
        _ => {
            return Err(EngineError::InvalidRequest(
                "invalid histogram_bins".to_owned(),
            ));
        }
    };
    blocks
        .try_reserve_exact(variables.len().saturating_mul(2))
        .map_err(|_| EngineError::AllocationFailed)?;

    for (index, name) in variables.iter().enumerate() {
        check_cancelled(cancelled)?;
        let column = dataset
            .column(name)
            .ok_or_else(|| EngineError::ColumnNotFound(name.clone()))?;
        let mut values = Vec::new();
        values
            .try_reserve_exact(column.data().len())
            .map_err(|_| EngineError::AllocationFailed)?;
        let mut effective_n = 0_u64;
        for row in 0..column.data().len() {
            if row & 1023 == 0 {
                check_cancelled(cancelled)?;
            }
            let weight = match frequency_weights.as_deref() {
                Some(weights) => {
                    let Some(weight) = weights[row] else {
                        continue;
                    };
                    weight
                }
                None => 1,
            };
            if weight == 0 {
                continue;
            }
            let Some(value) = numeric_value_at(column, row)? else {
                continue;
            };
            effective_n = effective_n
                .checked_add(weight)
                .filter(|total| *total <= MAX_FREQUENCY_WEIGHT_TOTAL)
                .ok_or_else(|| {
                    EngineError::InvalidRequest("frequency-weight total exceeds 2^53".to_owned())
                })?;
            values.push((value, weight));
        }
        if effective_n == 0 {
            return Err(EngineError::EmptySample);
        }
        sort_frequency_values_cancellable(&mut values, cancelled)?;
        let minimum = values[0].0;
        let maximum = values[values.len() - 1].0;
        let q1 = frequency_quantile_type7(&values, effective_n, 0.25)
            .ok_or_else(|| EngineError::InvalidRequest("invalid histogram quartile".to_owned()))?;
        let median = frequency_quantile_type7(&values, effective_n, 0.5)
            .ok_or_else(|| EngineError::InvalidRequest("invalid exploratory median".to_owned()))?;
        let q3 = frequency_quantile_type7(&values, effective_n, 0.75)
            .ok_or_else(|| EngineError::InvalidRequest("invalid histogram quartile".to_owned()))?;
        let range = maximum - minimum;
        if !range.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index });
        }
        let sample = ExploreVariable {
            name,
            index,
            values: &values,
            effective_n,
            minimum,
            maximum,
            q1,
            median,
            q3,
        };
        let histogram = build_histogram_chart(&sample, bins, cancelled)?;
        let qq = build_normal_qq_chart(&sample, cancelled)?;
        blocks.push(ResultBlock::Chart(histogram));
        blocks.push(ResultBlock::Chart(qq));
    }
    check_cancelled(cancelled)?;
    Ok(blocks)
}

struct ExploreVariable<'a> {
    name: &'a str,
    index: usize,
    values: &'a [(f64, u64)],
    effective_n: u64,
    minimum: f64,
    maximum: f64,
    q1: f64,
    median: f64,
    q3: f64,
}

fn build_histogram_chart(
    sample: &ExploreVariable<'_>,
    bins: usize,
    cancelled: Option<&AtomicBool>,
) -> Result<ChartBlock, EngineError> {
    let mut counts = Vec::new();
    counts
        .try_reserve_exact(bins)
        .map_err(|_| EngineError::AllocationFailed)?;
    counts.resize(bins, 0.0);
    let range = sample.maximum - sample.minimum;
    for (row, (value, weight)) in sample.values.iter().enumerate() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let bin = if range == 0.0 {
            0
        } else if *value == sample.maximum {
            bins - 1
        } else {
            (((*value - sample.minimum) / range * bins as f64).floor() as usize).min(bins - 1)
        };
        counts[bin] += *weight as f64;
        if !counts[bin].is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index: row });
        }
    }

    let mut centers = Vec::new();
    centers
        .try_reserve_exact(bins)
        .map_err(|_| EngineError::AllocationFailed)?;
    for bin in 0..bins {
        let center = if range == 0.0 {
            sample.minimum
        } else {
            sample.minimum + range * ((bin as f64 + 0.5) / bins as f64)
        };
        if !center.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index: bin });
        }
        centers.push(center);
    }

    Ok(ChartBlock {
        id: format!("descriptives.explore.histogram.{}", sample.index),
        chart_kind: "generic".to_owned(),
        title: format!("Histogram — {}", sample.name),
        x_axis: ChartAxis {
            label: sample.name.to_owned(),
        },
        y_axis: ChartAxis {
            label: "Frequency".to_owned(),
        },
        series: vec![ChartSeries {
            name: sample.name.to_owned(),
            kind: "bars".to_owned(),
            x: centers,
            y: counts,
            lo: Vec::new(),
            hi: Vec::new(),
        }],
        annotations: vec![format!(
            "Equal-width histogram with {bins} bins; final bin includes the maximum. Frequency uses effective replicated-case N={}.",
            sample.effective_n
        )],
    })
}

fn build_normal_qq_chart(
    sample: &ExploreVariable<'_>,
    cancelled: Option<&AtomicBool>,
) -> Result<ChartBlock, EngineError> {
    let point_count = usize::try_from(sample.effective_n.min(MAX_EXPLORE_CHART_POINTS as u64))
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut theoretical = Vec::new();
    theoretical
        .try_reserve_exact(point_count)
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut observed = Vec::new();
    observed
        .try_reserve_exact(point_count)
        .map_err(|_| EngineError::AllocationFailed)?;
    for point in 0..point_count {
        if point & 127 == 0 {
            check_cancelled(cancelled)?;
        }
        let rank = if point_count == 1 {
            0
        } else {
            ((point as f64 * (sample.effective_n - 1) as f64) / (point_count - 1) as f64).round()
                as u64
        };
        let probability = ((rank as f64 + 0.5) / sample.effective_n as f64)
            .clamp(f64::EPSILON, 1.0 - f64::EPSILON);
        let expected = inverse_standard_normal(probability);
        let actual = frequency_order_statistic(sample.values, rank)
            .ok_or_else(|| EngineError::InvalidRequest("invalid Q-Q order statistic".to_owned()))?;
        if !expected.is_finite() || !actual.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index: point });
        }
        theoretical.push(expected);
        observed.push(actual);
    }

    let slope = (sample.q3 - sample.q1) / 1.348_979_500_392_163_4;
    if !slope.is_finite() {
        return Err(EngineError::NonFiniteIntermediate {
            index: sample.index,
        });
    }
    let line_start = theoretical.first().copied().unwrap_or(0.0);
    let line_end = theoretical.last().copied().unwrap_or(0.0);
    let line_y = [
        sample.median + slope * line_start,
        sample.median + slope * line_end,
    ];
    if line_y.iter().any(|value| !value.is_finite()) {
        return Err(EngineError::NonFiniteIntermediate {
            index: sample.index,
        });
    }

    Ok(ChartBlock {
        id: format!("descriptives.qq.{}", sample.index),
        chart_kind: "qq".to_owned(),
        title: format!("Normal Q-Q plot — {}", sample.name),
        x_axis: ChartAxis {
            label: "Theoretical standard-normal quantile".to_owned(),
        },
        y_axis: ChartAxis {
            label: format!("Observed quantile — {}", sample.name),
        },
        series: vec![
            ChartSeries {
                name: "Observed quantiles".to_owned(),
                kind: "points".to_owned(),
                x: theoretical.clone(),
                y: observed,
                lo: Vec::new(),
                hi: Vec::new(),
            },
            ChartSeries {
                name: "Quartile reference line".to_owned(),
                kind: "line".to_owned(),
                x: vec![line_start, line_end],
                y: line_y.to_vec(),
                lo: Vec::new(),
                hi: Vec::new(),
            },
        ],
        annotations: vec![format!(
            "Deterministic normal Q-Q points; at most {MAX_EXPLORE_CHART_POINTS} plotted. Plotting positions are (rank+0.5)/N; line passes through the observed median and quartiles."
        )],
    })
}
