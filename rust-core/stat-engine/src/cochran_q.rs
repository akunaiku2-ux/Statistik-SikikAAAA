use std::collections::HashSet;
use std::sync::atomic::AtomicBool;

use stat_data::{Column, Dataset, Measure, Value, MAX_FREQUENCY_WEIGHT_TOTAL};

use super::{
    category_at, category_cmp, category_label, check_cancelled, dataset_frequency_weights, gamma_q,
    EngineError, MethodOptionValue, MethodRequest, ResultBlock, ResultWarning, TableBlock,
    TableCell,
};

const MIN_CONDITIONS: usize = 3;
const MAX_CONDITIONS: usize = 64;

/// Cochran's Q test for three or more matched binary measurements.
pub(super) fn run_cochran_q(
    dataset: &Dataset,
    request: &MethodRequest,
    options: &std::collections::BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    check_cancelled(cancelled)?;
    let names = request.roles.get("variables").ok_or_else(|| {
        EngineError::InvalidRequest("required role variables is missing".to_owned())
    })?;
    if !(MIN_CONDITIONS..=MAX_CONDITIONS).contains(&names.len()) {
        return Err(EngineError::InvalidRequest(format!(
            "Cochran's Q requires {MIN_CONDITIONS} to {MAX_CONDITIONS} matched binary variables"
        )));
    }
    let mut unique_names = HashSet::new();
    unique_names
        .try_reserve(names.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut columns = Vec::<&Column>::new();
    columns
        .try_reserve_exact(names.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    for name in names {
        check_cancelled(cancelled)?;
        if !unique_names.insert(name.clone()) {
            return Err(EngineError::InvalidRequest(format!(
                "variable {name} occurs more than once"
            )));
        }
        let column = dataset
            .column(name)
            .ok_or_else(|| EngineError::ColumnNotFound(name.clone()))?;
        if !matches!(column.measure(), Measure::Nominal | Measure::Ordinal) {
            return Err(EngineError::InvalidRequest(format!(
                "Cochran's Q requires nominal or ordinal binary variables; {name} is {:?}",
                column.measure()
            )));
        }
        columns.push(column);
    }
    let na_action = match options.get("na_action") {
        Some(MethodOptionValue::String(action)) if action == "fail" || action == "omit" => {
            action.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "na_action must be either fail or omit".to_owned(),
            ))
        }
    };

    let weights = dataset_frequency_weights(dataset, cancelled)?;
    let mut levels = Vec::<Value>::new();
    let mut row_values = Vec::<Value>::new();
    row_values
        .try_reserve_exact(columns.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    for row in 0..dataset.row_count() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let weight_is_usable = match weights.as_ref() {
            Some(weights) => {
                matches!(weights.get(row).copied().flatten(), Some(weight) if weight > 0)
            }
            None => true,
        };
        if !weight_is_usable {
            continue;
        }
        row_values.clear();
        for column in &columns {
            let Some(value) = category_at(column, row) else {
                row_values.clear();
                break;
            };
            row_values.push(value);
        }
        if row_values.len() != columns.len() {
            continue;
        }
        for value in &row_values {
            if !levels
                .iter()
                .any(|level| category_cmp(level, value).is_eq())
            {
                levels
                    .try_reserve(1)
                    .map_err(|_| EngineError::AllocationFailed)?;
                levels.push(value.clone());
                if levels.len() > 2 {
                    return Err(EngineError::InvalidRequest(
                        "Cochran's Q inputs must share exactly two observed categories".to_owned(),
                    ));
                }
            }
        }
    }
    levels.sort_by(category_cmp);
    if levels.len() != 2 {
        return Err(EngineError::InvalidRequest(
            "Cochran's Q inputs must share exactly two observed categories".to_owned(),
        ));
    }

    let mut condition_successes = vec![0_u64; columns.len()];
    let mut effective_n = 0_u64;
    let mut complete_rows = 0_usize;
    let mut dropped_rows = 0_usize;
    let mut sum_row_variance = 0.0_f64;
    let mut row_variance_correction = 0.0_f64;
    let mut discordant_effective_n = 0_u64;
    let mut states = Vec::new();
    states
        .try_reserve_exact(columns.len())
        .map_err(|_| EngineError::AllocationFailed)?;

    for row in 0..dataset.row_count() {
        if row & 255 == 0 {
            check_cancelled(cancelled)?;
        }
        let weight = match weights.as_ref() {
            Some(weights) => match weights[row] {
                Some(0) => continue,
                Some(weight) => weight,
                None => {
                    dropped_rows = dropped_rows.saturating_add(1);
                    continue;
                }
            },
            None => 1,
        };
        states.clear();
        let mut complete = true;
        for column in &columns {
            let Some(value) = category_at(column, row) else {
                complete = false;
                break;
            };
            states.push(binary_index(&levels, &value)?);
        }
        if !complete {
            dropped_rows = dropped_rows.saturating_add(1);
            continue;
        }
        complete_rows = complete_rows
            .checked_add(1)
            .ok_or_else(|| EngineError::InvalidRequest("complete-row count overflow".to_owned()))?;
        effective_n = effective_n
            .checked_add(weight)
            .filter(|count| *count <= MAX_FREQUENCY_WEIGHT_TOTAL)
            .ok_or_else(|| {
                EngineError::InvalidRequest("effective N exceeds supported count".to_owned())
            })?;
        let successes = states.iter().filter(|state| **state == 1).count();
        if successes > 0 && successes < columns.len() {
            discordant_effective_n =
                discordant_effective_n.checked_add(weight).ok_or_else(|| {
                    EngineError::InvalidRequest("discordant subject count overflow".to_owned())
                })?;
        }
        for (condition, state) in states.iter().enumerate() {
            if *state == 1 {
                condition_successes[condition] = condition_successes[condition]
                    .checked_add(weight)
                    .filter(|count| *count <= MAX_FREQUENCY_WEIGHT_TOTAL)
                    .ok_or_else(|| {
                        EngineError::InvalidRequest("condition success count overflow".to_owned())
                    })?;
            }
        }
        let row_successes = successes as f64;
        let row_term = weight as f64 * row_successes * (columns.len() - successes) as f64;
        let adjusted = row_term - row_variance_correction;
        let next = sum_row_variance + adjusted;
        row_variance_correction = (next - sum_row_variance) - adjusted;
        sum_row_variance = next;
    }
    if na_action == "fail" && dropped_rows > 0 {
        return Err(EngineError::InvalidRequest(format!(
            "{dropped_rows} incomplete or unusable cases found; use na_action=omit to exclude them"
        )));
    }
    if effective_n == 0 {
        return Err(EngineError::EmptySample);
    }

    // k*sum(C_j^2) - (sum(C_j))^2 equals sum_{j<l}(C_j-C_l)^2;
    // the pairwise form avoids cancellation in large, nearly equal margins.
    let mut numerator_base = 0.0_f64;
    let mut numerator_correction = 0.0_f64;
    for left in 0..condition_successes.len() {
        for right in left + 1..condition_successes.len() {
            check_cancelled(cancelled)?;
            let difference = condition_successes[left].abs_diff(condition_successes[right]) as f64;
            let term = difference * difference - numerator_correction;
            let next = numerator_base + term;
            numerator_correction = (next - numerator_base) - term;
            numerator_base = next;
        }
    }
    if sum_row_variance <= 0.0 || !sum_row_variance.is_finite() {
        return Err(EngineError::InvalidRequest(
            "Cochran's Q is undefined when every complete subject has the same response across conditions".to_owned(),
        ));
    }
    let statistic = (columns.len() - 1) as f64 * numerator_base / sum_row_variance;
    if !statistic.is_finite() || statistic < 0.0 {
        return Err(EngineError::NonFiniteIntermediate {
            index: columns.len(),
        });
    }
    let degrees_freedom = columns.len() - 1;
    let p_value = gamma_q(degrees_freedom as f64 * 0.5, statistic * 0.5)
        .filter(|value| value.is_finite())
        .ok_or(EngineError::NonFiniteIntermediate {
            index: degrees_freedom,
        })?;

    let condition_rows = columns
        .iter()
        .zip(&condition_successes)
        .map(|(column, successes)| {
            Ok(vec![
                TableCell::Text(column.name().to_owned()),
                TableCell::Text(category_label(column, &levels[1])),
                TableCell::Integer(count_as_usize(*successes)?),
                TableCell::Number(Some(100.0 * *successes as f64 / effective_n as f64)),
            ])
        })
        .collect::<Result<Vec<_>, EngineError>>()?;
    let condition_table = TableBlock {
        id: "general.crosstabs.cochran_q.conditions".to_owned(),
        title: "Binary response by matched condition".to_owned(),
        columns: vec![
            super::table_column("condition", "Condition", "text", 0),
            super::table_column("success_category", "Success category", "text", 0),
            super::table_column("successes", "Successes", "int", 0),
            super::table_column("success_percent", "Success percent", "num", 6),
        ],
        rows: condition_rows,
        notes: vec![format!(
            "The second category in ascending stored-value order ({}) is treated as success for all conditions.",
            category_label(columns[0], &levels[1])
        )],
    };
    let result_table = TableBlock {
        id: "general.crosstabs.cochran_q".to_owned(),
        title: "Cochran's Q test".to_owned(),
        columns: vec![
            super::table_column("n", "Usable matched subjects", "int", 0),
            super::table_column("complete_rows", "Complete rows", "int", 0),
            super::table_column("missing", "Omitted rows", "int", 0),
            super::table_column("conditions", "Conditions", "int", 0),
            super::table_column("statistic", "Q", "num", 8),
            super::table_column("df", "df", "int", 0),
            super::table_column("p_value", "p-value", "p", 8),
        ],
        rows: vec![vec![
            TableCell::Integer(count_as_usize(effective_n)?),
            TableCell::Integer(complete_rows),
            TableCell::Integer(dropped_rows),
            TableCell::Integer(columns.len()),
            TableCell::Number(Some(statistic)),
            TableCell::Integer(degrees_freedom),
            TableCell::Number(Some(p_value)),
        ]],
        notes: vec![
            "The chi-square approximation has k−1 degrees of freedom. A significant omnibus result indicates that at least one matched-condition success proportion differs; this method does not perform post-hoc pairwise tests.".to_owned(),
            "Active integer frequency weights replicate complete matched subjects; design-based survey inference is not estimated.".to_owned(),
        ],
    };
    let mut warnings = Vec::new();
    if dropped_rows > 0 {
        warnings.push(ResultWarning {
            code: "W_LISTWISE_DELETION".to_owned(),
            message_id: format!(
                "{dropped_rows} baris tidak lengkap dikeluarkan dari uji Cochran Q."
            ),
            message_en: format!("{dropped_rows} incomplete rows were omitted from Cochran's Q."),
        });
    }
    if discordant_effective_n < 4
        || discordant_effective_n.saturating_mul(columns.len() as u64) < 24
    {
        warnings.push(ResultWarning {
            code: "W_SMALL_SAMPLE_Q_APPROXIMATION".to_owned(),
            message_id: format!("Hanya {discordant_effective_n} subjek efektif bervariasi; pendekatan chi-kuadrat Cochran Q mungkin kurang akurat."),
            message_en: format!("Only {discordant_effective_n} effective subjects vary across conditions; Cochran's chi-square approximation may be inaccurate."),
        });
    }
    check_cancelled(cancelled)?;
    Ok((
        vec![
            ResultBlock::Table(condition_table),
            ResultBlock::Table(result_table),
        ],
        warnings,
    ))
}

fn binary_index(levels: &[Value], value: &Value) -> Result<usize, EngineError> {
    levels
        .iter()
        .position(|level| category_cmp(level, value).is_eq())
        .ok_or_else(|| EngineError::InvalidRequest("binary category lookup failed".to_owned()))
}

fn count_as_usize(value: u64) -> Result<usize, EngineError> {
    usize::try_from(value).map_err(|_| {
        EngineError::InvalidRequest(
            "matched count exceeds this platform's integer range".to_owned(),
        )
    })
}

#[cfg(test)]
mod tests {
    use stat_data::{Column, ColumnData, Dataset, DatasetHistory, DatasetOperation};

    use crate::{CompatibilityProfile, MethodOptionValue, MethodRequest, ResultBlock, TableCell};

    use super::run_cochran_q;

    fn dataset(id: &str, patterns: &[(bool, bool, bool)]) -> Dataset {
        Dataset::new(
            id,
            "Matched binary conditions",
            patterns.len(),
            vec![
                Column::new(
                    "A",
                    ColumnData::Bool(patterns.iter().map(|row| Some(row.0)).collect()),
                )
                .unwrap(),
                Column::new(
                    "B",
                    ColumnData::Bool(patterns.iter().map(|row| Some(row.1)).collect()),
                )
                .unwrap(),
                Column::new(
                    "C",
                    ColumnData::Bool(patterns.iter().map(|row| Some(row.2)).collect()),
                )
                .unwrap(),
            ],
        )
        .unwrap()
    }

    fn request(dataset: &Dataset) -> MethodRequest {
        let mut request = MethodRequest::new(
            "general.crosstabs.cochran_q",
            dataset.dataset_id(),
            CompatibilityProfile::Neutral,
        );
        request.roles.insert(
            "variables".to_owned(),
            vec!["A".to_owned(), "B".to_owned(), "C".to_owned()],
        );
        request
    }

    fn options(na_action: &str) -> std::collections::BTreeMap<String, MethodOptionValue> {
        std::collections::BTreeMap::from([(
            "na_action".to_owned(),
            MethodOptionValue::String(na_action.to_owned()),
        )])
    }

    #[test]
    fn cochran_q_matches_desc_tools_known_answer_and_enforces_three_conditions() {
        let patterns = [
            (false, false, false),
            (true, false, false),
            (false, true, false),
            (true, true, false),
            (false, false, true),
            (true, false, true),
            (false, true, true),
            (true, true, true),
        ];
        let frequencies = [6_i64, 2, 2, 6, 16, 4, 4, 6];
        let weighted = Dataset::new(
            "cochran.known",
            "Published Cochran Q example",
            patterns.len(),
            vec![
                Column::new(
                    "A",
                    ColumnData::Bool(patterns.iter().map(|row| Some(row.0)).collect()),
                )
                .unwrap(),
                Column::new(
                    "B",
                    ColumnData::Bool(patterns.iter().map(|row| Some(row.1)).collect()),
                )
                .unwrap(),
                Column::new(
                    "C",
                    ColumnData::Bool(patterns.iter().map(|row| Some(row.2)).collect()),
                )
                .unwrap(),
                Column::new(
                    "freq",
                    ColumnData::I64(frequencies.iter().copied().map(Some).collect()),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let mut history = DatasetHistory::new(weighted);
        history
            .apply(DatasetOperation::SetWeightColumn {
                column: Some("freq".to_owned()),
            })
            .unwrap();
        let weighted = history.current_dataset();
        let (blocks, warnings) =
            run_cochran_q(weighted, &request(weighted), &options("fail"), None).unwrap();
        assert!(warnings.is_empty());
        let ResultBlock::Table(test) = &blocks[1] else {
            panic!("Cochran Q output must be a table");
        };
        assert_eq!(test.rows[0][0], TableCell::Integer(46));
        assert_eq!(test.rows[0][3], TableCell::Integer(3));
        assert!(matches!(
            test.rows[0][4],
            TableCell::Number(Some(q)) if (q - 8.470588235294118).abs() < 1.0e-12
        ));
        assert_eq!(test.rows[0][5], TableCell::Integer(2));
        assert!(matches!(
            test.rows[0][6],
            TableCell::Number(Some(p)) if (p - 0.014475552056282438).abs() < 1.0e-12
        ));

        let two = [
            (false, false, false),
            (true, true, false),
            (false, true, false),
            (true, false, false),
        ];
        let two_dataset = Dataset::new(
            "cochran.two",
            "Two conditions",
            two.len(),
            vec![
                Column::new(
                    "A",
                    ColumnData::Bool(two.iter().map(|row| Some(row.0)).collect()),
                )
                .unwrap(),
                Column::new(
                    "B",
                    ColumnData::Bool(two.iter().map(|row| Some(row.1)).collect()),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let mut two_request = MethodRequest::new(
            "general.crosstabs.cochran_q",
            two_dataset.dataset_id(),
            CompatibilityProfile::Neutral,
        );
        two_request
            .roles
            .insert("variables".to_owned(), vec!["A".to_owned(), "B".to_owned()]);
        assert!(run_cochran_q(&two_dataset, &two_request, &options("omit"), None).is_err());
    }

    #[test]
    fn cochran_q_omits_incomplete_subjects_and_observes_fail_policy() {
        let dataset = Dataset::new(
            "cochran.missing",
            "Missing paired data",
            6,
            vec![
                Column::new(
                    "A",
                    ColumnData::Bool(vec![
                        Some(false),
                        Some(true),
                        Some(false),
                        Some(true),
                        Some(false),
                        None,
                    ]),
                )
                .unwrap(),
                Column::new(
                    "B",
                    ColumnData::Bool(vec![
                        Some(false),
                        Some(false),
                        Some(true),
                        Some(true),
                        Some(true),
                        Some(true),
                    ]),
                )
                .unwrap(),
                Column::new(
                    "C",
                    ColumnData::Bool(vec![
                        Some(false),
                        Some(true),
                        Some(true),
                        Some(false),
                        Some(true),
                        Some(false),
                    ]),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let (blocks, warnings) =
            run_cochran_q(&dataset, &request(&dataset), &options("omit"), None).unwrap();
        assert!(warnings
            .iter()
            .any(|warning| warning.code == "W_LISTWISE_DELETION"));
        assert!(warnings
            .iter()
            .any(|warning| warning.code == "W_SMALL_SAMPLE_Q_APPROXIMATION"));
        let ResultBlock::Table(test) = &blocks[1] else {
            panic!("Cochran Q output must be a table");
        };
        assert_eq!(test.rows[0][0], TableCell::Integer(5));
        assert_eq!(test.rows[0][2], TableCell::Integer(1));
        assert!(run_cochran_q(&dataset, &request(&dataset), &options("fail"), None).is_err());
    }

    #[test]
    fn cochran_q_rejects_no_within_subject_variation_and_supports_cancellation() {
        let constant = dataset(
            "cochran.constant",
            &[(false, false, false), (true, true, true)],
        );
        assert!(run_cochran_q(&constant, &request(&constant), &options("omit"), None).is_err());
        let cancelled = std::sync::atomic::AtomicBool::new(true);
        assert!(run_cochran_q(
            &constant,
            &request(&constant),
            &options("omit"),
            Some(&cancelled)
        )
        .is_err());
    }
}
