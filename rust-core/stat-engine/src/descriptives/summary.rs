//! Engine execution for `general.descriptives.summary`.

use std::sync::atomic::AtomicBool;

use stat_data::Dataset;

use super::super::{
    check_cancelled, dataset_frequency_weights, summarize_column_frequency_weighted_inner,
    summarize_column_inner, table_column, EngineError, MethodRequest, ResultBlock, TableBlock,
    TableCell,
};

pub(crate) fn run_summary(
    dataset: &Dataset,
    request: &MethodRequest,
    cancelled: Option<&AtomicBool>,
) -> Result<Vec<ResultBlock>, EngineError> {
    let variables = request.roles.get("variables").ok_or_else(|| {
        EngineError::InvalidRequest("required role variables is missing".to_owned())
    })?;
    let frequency_weights = dataset_frequency_weights(dataset, cancelled)?;
    let mut rows = Vec::new();
    rows.try_reserve_exact(variables.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    for name in variables {
        check_cancelled(cancelled)?;
        let column = dataset
            .column(name)
            .ok_or_else(|| EngineError::ColumnNotFound(name.clone()))?;
        let summary = match frequency_weights.as_deref() {
            Some(weights) => summarize_column_frequency_weighted_inner(column, weights, cancelled)?,
            None => summarize_column_inner(column, cancelled)?,
        };
        rows.push(vec![
            TableCell::Text(name.clone()),
            TableCell::Integer(summary.n),
            TableCell::Integer(summary.missing),
            TableCell::Number(Some(summary.mean)),
            TableCell::Number(summary.sample_std_dev),
            TableCell::Number(summary.standard_error_mean),
            TableCell::Number(Some(summary.min)),
            TableCell::Number(Some(summary.q1)),
            TableCell::Number(Some(summary.median)),
            TableCell::Number(Some(summary.q3)),
            TableCell::Number(Some(summary.max)),
            TableCell::Number(Some(summary.iqr)),
            TableCell::Number(summary.skewness),
            TableCell::Number(summary.excess_kurtosis),
            TableCell::Number(summary.standard_error_skewness),
            TableCell::Number(summary.standard_error_excess_kurtosis),
            TableCell::Number(summary.mean_ci_95.map(|interval| interval.0)),
            TableCell::Number(summary.mean_ci_95.map(|interval| interval.1)),
        ]);
    }
    Ok(vec![ResultBlock::Table(TableBlock {
        id: "descriptives.summary".to_owned(),
        title: "Descriptive Statistics".to_owned(),
        columns: vec![
            table_column("variable", "Variable", "text", 0),
            table_column("n", "N", "int", 0),
            table_column("missing", "Missing", "int", 0),
            table_column("mean", "Mean", "num", 6),
            table_column("sample_std_dev", "Std. deviation", "num", 6),
            table_column("standard_error_mean", "Std. error mean", "num", 6),
            table_column("min", "Minimum", "num", 6),
            table_column("q1", "Q1", "num", 6),
            table_column("median", "Median", "num", 6),
            table_column("q3", "Q3", "num", 6),
            table_column("max", "Maximum", "num", 6),
            table_column("iqr", "IQR", "num", 6),
            table_column("skewness", "Skewness (adjusted)", "num", 6),
            table_column("excess_kurtosis", "Excess kurtosis (adjusted)", "num", 6),
            table_column(
                "standard_error_skewness",
                "SE skewness (normal theory)",
                "num",
                6,
            ),
            table_column(
                "standard_error_excess_kurtosis",
                "SE excess kurtosis (normal theory)",
                "num",
                6,
            ),
            table_column("mean_ci_95_lower", "Mean 95% CI lower", "num", 6),
            table_column("mean_ci_95_upper", "Mean 95% CI upper", "num", 6),
        ],
        rows,
        notes: {
            let mut notes = vec![
                "Standard deviation uses denominator n-1; quartiles use Hyndman-Fan type 7. Skewness is adjusted Fisher-Pearson G1; kurtosis is bias-corrected excess (normal = 0). Their standard errors are normal-theory null standard errors. Mean interval is two-sided 95% Student-t; shape moments are undefined for constant samples or insufficient n.".to_owned(),
            ];
            if frequency_weights.is_some() {
                notes.push("Frequency weights treat each positive integer weight as replicated cases; N is the contributing weight sum, sample variance uses N-1, and quartiles use Hyndman-Fan type 7 without expanding rows. Missing counts are raw excluded rows; zero weights are excluded but not missing.".to_owned());
            }
            notes
        },
    })])
}
