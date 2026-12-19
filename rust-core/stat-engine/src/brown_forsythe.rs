use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;

use stat_data::Dataset;

use super::{
    EngineError, MethodOptionValue, MethodRequest, ResultBlock, ResultWarning, TableCell,
};

/// Brown-Forsythe's robust homogeneity-of-variance test: Levene's ANOVA on
/// absolute deviations from each group's median.
pub(super) fn run_brown_forsythe(
    dataset: &Dataset,
    request: &MethodRequest,
    options: &BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    let na_action = options.get("na_action").cloned().ok_or_else(|| {
        EngineError::InvalidRequest("na_action option is missing".to_owned())
    })?;
    let mut median_centered_options = BTreeMap::new();
    median_centered_options.insert(
        "center".to_owned(),
        MethodOptionValue::String("median".to_owned()),
    );
    median_centered_options.insert("na_action".to_owned(), na_action);
    let (mut blocks, warnings) =
        super::run_levene(dataset, request, &median_centered_options, cancelled)?;
    let Some(ResultBlock::Table(table)) = blocks.first_mut() else {
        return Err(EngineError::InvalidRequest(
            "Brown-Forsythe engine did not produce its expected result table".to_owned(),
        ));
    };
    table.id = "assumptions.brown_forsythe".to_owned();
    table.title = "Brown-Forsythe test of homogeneity of variances".to_owned();
    if let Some(note) = table.notes.first_mut() {
        *note = "Absolute deviations are centered on each group's median; the test is a one-way ANOVA of those deviations, as in the Brown-Forsythe robust variance test.".to_owned();
    }
    if let Some(TableCell::Number(Some(statistic))) = table
        .rows
        .first()
        .and_then(|row| row.get(4))
    {
        if !statistic.is_finite() || *statistic < 0.0 {
            return Err(EngineError::NonFiniteIntermediate { index: 0 });
        }
    }
    Ok((blocks, warnings))
}
