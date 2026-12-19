use std::sync::atomic::AtomicBool;

use stat_data::{Dataset, Measure, Value};

use super::{
    category_at, category_cmp, category_label, check_cancelled, dataset_frequency_weights, gamma_q,
    log_gamma, EngineError, MethodOptionValue, MethodRequest, ResultBlock, ResultWarning,
    TableBlock, TableCell,
};

const MAX_EXACT_DISCORDANT_PAIRS: u64 = 1_000_000;

/// McNemar's marginal-homogeneity test for two matched binary measurements.
pub(super) fn run_mcnemar(
    dataset: &Dataset,
    request: &MethodRequest,
    options: &std::collections::BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    check_cancelled(cancelled)?;
    let first_name = one_role(request, "first")?;
    let second_name = one_role(request, "second")?;
    if first_name == second_name {
        return Err(EngineError::InvalidRequest(
            "McNemar requires two different paired variables".to_owned(),
        ));
    }
    let first = dataset
        .column(first_name)
        .ok_or_else(|| EngineError::ColumnNotFound(first_name.to_owned()))?;
    let second = dataset
        .column(second_name)
        .ok_or_else(|| EngineError::ColumnNotFound(second_name.to_owned()))?;
    for column in [first, second] {
        if !matches!(column.measure(), Measure::Nominal | Measure::Ordinal) {
            return Err(EngineError::InvalidRequest(format!(
                "McNemar requires nominal or ordinal binary variables; {} is {:?}",
                column.name(),
                column.measure()
            )));
        }
    }

    let exact = bool_option(options, "exact")?;
    let continuity = bool_option(options, "continuity")?;
    let na_action = string_option(options, "na_action")?;
    if na_action != "fail" && na_action != "omit" {
        return Err(EngineError::InvalidRequest(
            "na_action must be either fail or omit".to_owned(),
        ));
    }

    let weights = dataset_frequency_weights(dataset, cancelled)?;
    let mut levels = Vec::<Value>::new();
    for row in 0..dataset.row_count() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let has_usable_weight = match weights.as_ref() {
            Some(weights) => {
                matches!(weights.get(row).copied().flatten(), Some(weight) if weight > 0)
            }
            None => true,
        };
        if !has_usable_weight {
            continue;
        }
        let (Some(first_value), Some(second_value)) =
            (category_at(first, row), category_at(second, row))
        else {
            continue;
        };
        for value in [Some(first_value), Some(second_value)]
            .into_iter()
            .flatten()
        {
            if !levels
                .iter()
                .any(|level| category_cmp(level, &value).is_eq())
            {
                levels
                    .try_reserve(1)
                    .map_err(|_| EngineError::AllocationFailed)?;
                levels.push(value);
            }
        }
    }
    levels.sort_by(category_cmp);
    if levels.len() != 2 {
        return Err(EngineError::InvalidRequest(format!(
            "McNemar requires exactly two observed categories shared by {first_name} and {second_name}"
        )));
    }

    // [first=0, second=0; first=0, second=1; first=1, second=0; first=1, second=1]
    let mut cells = [0_u64; 4];
    let mut effective_n = 0_u64;
    let mut dropped = 0_usize;
    for row in 0..dataset.row_count() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let weight = match weights.as_ref() {
            Some(weights) => match weights[row] {
                Some(0) => continue,
                Some(weight) => weight,
                None => {
                    dropped = dropped.saturating_add(1);
                    continue;
                }
            },
            None => 1,
        };
        let (Some(first_value), Some(second_value)) =
            (category_at(first, row), category_at(second, row))
        else {
            dropped = dropped.saturating_add(1);
            continue;
        };
        let first_state = binary_index(&levels, &first_value)?;
        let second_state = binary_index(&levels, &second_value)?;
        let index = first_state * 2 + second_state;
        cells[index] = cells[index]
            .checked_add(weight)
            .filter(|count| *count <= stat_data::MAX_FREQUENCY_WEIGHT_TOTAL)
            .ok_or_else(|| EngineError::InvalidRequest("paired cell count overflow".to_owned()))?;
        effective_n = effective_n
            .checked_add(weight)
            .filter(|count| *count <= stat_data::MAX_FREQUENCY_WEIGHT_TOTAL)
            .ok_or_else(|| {
                EngineError::InvalidRequest("effective N exceeds supported count".to_owned())
            })?;
    }
    if na_action == "fail" && dropped > 0 {
        return Err(EngineError::InvalidRequest(format!(
            "{dropped} incomplete or unusable cases found; use na_action=omit to exclude them"
        )));
    }
    if effective_n == 0 {
        return Err(EngineError::EmptySample);
    }

    let discordant = cells[1]
        .checked_add(cells[2])
        .ok_or_else(|| EngineError::InvalidRequest("discordant count overflow".to_owned()))?;
    let (statistic, degrees_freedom, p_value, test_label) = if exact {
        if discordant > MAX_EXACT_DISCORDANT_PAIRS {
            return Err(EngineError::InvalidRequest(format!(
                "exact McNemar is limited to {MAX_EXACT_DISCORDANT_PAIRS} discordant pairs; disable exact for the chi-square approximation"
            )));
        }
        let p = exact_binomial_two_sided(cells[1].min(cells[2]), discordant, cancelled)?;
        (
            cells[1].min(cells[2]) as f64,
            None,
            p,
            "Exact binomial".to_owned(),
        )
    } else {
        let difference = cells[1].abs_diff(cells[2]) as f64;
        let adjusted = if continuity {
            (difference - 1.0).max(0.0)
        } else {
            difference
        };
        let statistic = if discordant == 0 {
            0.0
        } else {
            adjusted * adjusted / discordant as f64
        };
        let p = gamma_q(0.5, statistic * 0.5)
            .filter(|value| value.is_finite())
            .ok_or(EngineError::NonFiniteIntermediate { index: 0 })?;
        (
            statistic,
            Some(1_usize),
            p,
            if continuity {
                "Chi-square with continuity correction".to_owned()
            } else {
                "Asymptotic chi-square".to_owned()
            },
        )
    };

    let table = TableBlock {
        id: "general.crosstabs.mcnemar.counts".to_owned(),
        title: format!("Paired binary table: {first_name} × {second_name}"),
        columns: vec![
            super::table_column("first", first_name, "text", 0),
            super::table_column("second_0", &category_label(second, &levels[0]), "int", 0),
            super::table_column("second_1", &category_label(second, &levels[1]), "int", 0),
            super::table_column("total", "Total", "int", 0),
        ],
        rows: vec![
            vec![
                TableCell::Text(category_label(first, &levels[0])),
                TableCell::Integer(count_as_usize(cells[0])?),
                TableCell::Integer(count_as_usize(cells[1])?),
                TableCell::Integer(count_as_usize(cells[0] + cells[1])?),
            ],
            vec![
                TableCell::Text(category_label(first, &levels[1])),
                TableCell::Integer(count_as_usize(cells[2])?),
                TableCell::Integer(count_as_usize(cells[3])?),
                TableCell::Integer(count_as_usize(cells[2] + cells[3])?),
            ],
            vec![
                TableCell::Text("Total".to_owned()),
                TableCell::Integer(count_as_usize(cells[0] + cells[2])?),
                TableCell::Integer(count_as_usize(cells[1] + cells[3])?),
                TableCell::Integer(count_as_usize(effective_n)?),
            ],
        ],
        notes: vec![
            format!(
                "{dropped} incomplete cases omitted; usable frequency weights are treated as replicated matched pairs."
            ),
            format!(
                "Discordant pairs: {}/{} in the first-to-second category direction and {}/{} in the reverse direction.",
                cells[1],
                cells[0] + cells[1],
                cells[2],
                cells[2] + cells[3]
            ),
        ],
    };
    let result = TableBlock {
        id: "general.crosstabs.mcnemar".to_owned(),
        title: "McNemar marginal-homogeneity test".to_owned(),
        columns: vec![
            super::table_column("n", "Usable pairs", "int", 0),
            super::table_column("missing", "Omitted rows", "int", 0),
            super::table_column("discordant", "Discordant pairs", "int", 0),
            super::table_column("statistic", "Test statistic", "num", 8),
            super::table_column("df", "df", "int", 0),
            super::table_column("p_value", "p-value", "p", 8),
            super::table_column("test", "Test", "text", 0),
        ],
        rows: vec![vec![
            TableCell::Integer(count_as_usize(effective_n)?),
            TableCell::Integer(dropped),
            TableCell::Integer(count_as_usize(discordant)?),
            TableCell::Number(Some(statistic)),
            degrees_freedom.map_or(TableCell::Number(None), TableCell::Integer),
            TableCell::Number(Some(p_value)),
            TableCell::Text(test_label),
        ]],
        notes: vec![
            format!(
                "Test compares the two discordant cells; concordant pairs do not affect the statistic. First category is {}; second category is {}.",
                category_label(first, &levels[0]),
                category_label(first, &levels[1])
            ),
            if exact {
                "The exact two-sided binomial p-value conditions on the total discordant-pair count; the statistic column reports the smaller directional discordant count."
                    .to_owned()
            } else {
                format!(
                    "The chi-square approximation uses 1 degree of freedom{}.",
                    if continuity {
                        " and the continuity correction"
                    } else {
                        " without continuity correction"
                    }
                )
            },
        ],
    };
    let mut warnings = Vec::new();
    if dropped > 0 {
        warnings.push(ResultWarning {
            code: "W_LISTWISE_DELETION".to_owned(),
            message_id: format!("{dropped} kasus berpasangan tidak lengkap dikeluarkan."),
            message_en: format!("{dropped} incomplete paired cases were omitted."),
        });
    }
    if !exact && discordant < 25 {
        warnings.push(ResultWarning {
            code: "W_SMALL_DISCORDANT_SAMPLE".to_owned(),
            message_id: format!(
                "Hanya {discordant} pasangan tidak selaras; pendekatan chi-kuadrat dapat kurang akurat."
            ),
            message_en: format!(
                "Only {discordant} pairs are discordant; the chi-square approximation may be inaccurate."
            ),
        });
    }
    check_cancelled(cancelled)?;
    Ok((
        vec![ResultBlock::Table(table), ResultBlock::Table(result)],
        warnings,
    ))
}

fn one_role<'a>(request: &'a MethodRequest, key: &str) -> Result<&'a str, EngineError> {
    let values = request
        .roles
        .get(key)
        .ok_or_else(|| EngineError::InvalidRequest(format!("required role {key} is missing")))?;
    if values.len() != 1 {
        return Err(EngineError::InvalidRequest(format!(
            "role {key} must contain exactly one variable"
        )));
    }
    Ok(values[0].as_str())
}

fn bool_option(
    options: &std::collections::BTreeMap<String, MethodOptionValue>,
    key: &str,
) -> Result<bool, EngineError> {
    match options.get(key) {
        Some(MethodOptionValue::Boolean(value)) => Ok(*value),
        _ => Err(EngineError::InvalidRequest(format!(
            "option {key} must be boolean"
        ))),
    }
}

fn string_option<'a>(
    options: &'a std::collections::BTreeMap<String, MethodOptionValue>,
    key: &str,
) -> Result<&'a str, EngineError> {
    match options.get(key) {
        Some(MethodOptionValue::String(value)) => Ok(value),
        _ => Err(EngineError::InvalidRequest(format!(
            "option {key} must be a string"
        ))),
    }
}

fn binary_index(levels: &[Value], value: &Value) -> Result<usize, EngineError> {
    levels
        .iter()
        .position(|level| category_cmp(level, value).is_eq())
        .ok_or_else(|| EngineError::InvalidRequest("binary category lookup failed".to_owned()))
}

fn exact_binomial_two_sided(
    lower_count: u64,
    trials: u64,
    cancelled: Option<&AtomicBool>,
) -> Result<f64, EngineError> {
    if trials == 0 {
        return Ok(1.0);
    }
    let lower_count = lower_count.min(trials - lower_count);
    let n = trials as f64;
    let k = lower_count as f64;
    let log_probability = log_gamma(n + 1.0)
        - log_gamma(k + 1.0)
        - log_gamma(n - k + 1.0)
        - n * std::f64::consts::LN_2;
    let mut probability = log_probability.exp();
    let mut tail = probability;
    let mut correction = 0.0;
    for index in (1..=lower_count).rev() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        probability *= index as f64 / (trials - index + 1) as f64;
        let adjusted = probability - correction;
        let next = tail + adjusted;
        correction = (next - tail) - adjusted;
        tail = next;
    }
    Ok((2.0 * tail).clamp(0.0, 1.0))
}

fn count_as_usize(value: u64) -> Result<usize, EngineError> {
    usize::try_from(value).map_err(|_| {
        EngineError::InvalidRequest("paired count exceeds this platform's integer range".to_owned())
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use stat_data::{Column, ColumnData, Dataset, DatasetHistory, DatasetOperation};

    use crate::{CompatibilityProfile, MethodOptionValue, MethodRequest, ResultBlock, TableCell};

    use super::{exact_binomial_two_sided, run_mcnemar};

    fn options(
        exact: bool,
        continuity: bool,
        na_action: &str,
    ) -> BTreeMap<String, MethodOptionValue> {
        BTreeMap::from([
            ("exact".to_owned(), MethodOptionValue::Boolean(exact)),
            (
                "continuity".to_owned(),
                MethodOptionValue::Boolean(continuity),
            ),
            (
                "na_action".to_owned(),
                MethodOptionValue::String(na_action.to_owned()),
            ),
        ])
    }

    fn request(dataset: &Dataset) -> MethodRequest {
        let mut request = MethodRequest::new(
            "general.crosstabs.mcnemar",
            dataset.dataset_id(),
            CompatibilityProfile::Neutral,
        );
        request
            .roles
            .insert("first".to_owned(), vec!["before".to_owned()]);
        request
            .roles
            .insert("second".to_owned(), vec!["after".to_owned()]);
        request
    }

    fn known_pairs() -> Dataset {
        let before = vec![
            false, false, false, false, // 0 -> 0: 4
            false, false, false, false, false, // 0 -> 1: 5
            true,  // 1 -> 0: 1
            true, true, // 1 -> 1: 2
        ];
        let after = vec![
            false, false, false, false, true, true, true, true, true, false, true, true,
        ];
        Dataset::new(
            "mcnemar.known",
            "McNemar known-answer table",
            before.len(),
            vec![
                Column::new(
                    "before",
                    ColumnData::Bool(before.into_iter().map(Some).collect()),
                )
                .unwrap(),
                Column::new(
                    "after",
                    ColumnData::Bool(after.into_iter().map(Some).collect()),
                )
                .unwrap(),
            ],
        )
        .unwrap()
    }

    #[test]
    fn exact_binomial_matches_a_published_hand_calculation() {
        assert!((exact_binomial_two_sided(1, 6, None).unwrap() - 0.21875).abs() < 1.0e-14);
        assert_eq!(exact_binomial_two_sided(0, 0, None).unwrap(), 1.0);
    }

    #[test]
    fn mcnemar_reports_known_discordant_counts_and_exact_p_value() {
        let dataset = known_pairs();
        let (blocks, warnings) = run_mcnemar(
            &dataset,
            &request(&dataset),
            &options(true, false, "omit"),
            None,
        )
        .unwrap();
        assert!(warnings.is_empty());
        let ResultBlock::Table(counts) = &blocks[0] else {
            panic!("paired counts must be tabulated");
        };
        assert_eq!(counts.rows[0][1], TableCell::Integer(4));
        assert_eq!(counts.rows[0][2], TableCell::Integer(5));
        assert_eq!(counts.rows[1][1], TableCell::Integer(1));
        assert_eq!(counts.rows[1][2], TableCell::Integer(2));
        let ResultBlock::Table(test) = &blocks[1] else {
            panic!("McNemar result must be a table");
        };
        assert_eq!(test.rows[0][0], TableCell::Integer(12));
        assert_eq!(test.rows[0][2], TableCell::Integer(6));
        assert_eq!(test.rows[0][3], TableCell::Number(Some(1.0)));
        assert_eq!(test.rows[0][4], TableCell::Number(None));
        assert!(matches!(
            &test.rows[0][5],
            TableCell::Number(Some(value)) if (*value - 0.21875).abs() < 1.0e-12
        ));
    }

    #[test]
    fn mcnemar_continuity_corrected_chi_square_matches_reference() {
        let dataset = known_pairs();
        let (blocks, _) = run_mcnemar(
            &dataset,
            &request(&dataset),
            &options(false, true, "omit"),
            None,
        )
        .unwrap();
        let ResultBlock::Table(test) = &blocks[1] else {
            panic!("McNemar result must be a table");
        };
        assert_eq!(test.rows[0][3], TableCell::Number(Some(1.5)));
        assert!(
            matches!(test.rows[0][5], TableCell::Number(Some(p)) if (p - 0.22067136191984682).abs() < 1.0e-12)
        );
        assert_eq!(
            test.rows[0][6],
            TableCell::Text("Chi-square with continuity correction".to_owned())
        );
    }

    #[test]
    fn mcnemar_applies_frequency_weights_as_replicated_pairs_and_checks_missing_policy() {
        let dataset = known_pairs();
        let mut expanded = Vec::new();
        for row in 0..dataset.row_count() {
            let first = match dataset.column("before").unwrap().data() {
                ColumnData::Bool(values) => values[row].unwrap(),
                _ => unreachable!(),
            };
            let second = match dataset.column("after").unwrap().data() {
                ColumnData::Bool(values) => values[row].unwrap(),
                _ => unreachable!(),
            };
            expanded.push((first, second));
        }
        let weighted = Dataset::new(
            "mcnemar.weighted",
            "Weighted pairs",
            expanded.len(),
            vec![
                Column::new(
                    "before",
                    ColumnData::Bool(expanded.iter().map(|pair| Some(pair.0)).collect()),
                )
                .unwrap(),
                Column::new(
                    "after",
                    ColumnData::Bool(expanded.iter().map(|pair| Some(pair.1)).collect()),
                )
                .unwrap(),
                Column::new("weight", ColumnData::I64(vec![Some(2); expanded.len()])).unwrap(),
            ],
        )
        .unwrap();
        let mut history = DatasetHistory::new(weighted);
        history
            .apply(DatasetOperation::SetWeightColumn {
                column: Some("weight".to_owned()),
            })
            .unwrap();
        let weighted = history.current_dataset();
        let (weighted_blocks, _) = run_mcnemar(
            weighted,
            &request(weighted),
            &options(true, false, "omit"),
            None,
        )
        .unwrap();
        let expanded_pairs = expanded
            .iter()
            .flat_map(|pair| [*pair, *pair])
            .collect::<Vec<_>>();
        let expanded_dataset = Dataset::new(
            "mcnemar.expanded",
            "Expanded pairs",
            expanded_pairs.len(),
            vec![
                Column::new(
                    "before",
                    ColumnData::Bool(expanded_pairs.iter().map(|pair| Some(pair.0)).collect()),
                )
                .unwrap(),
                Column::new(
                    "after",
                    ColumnData::Bool(expanded_pairs.iter().map(|pair| Some(pair.1)).collect()),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let expanded_blocks = run_mcnemar(
            &expanded_dataset,
            &request(&expanded_dataset),
            &options(true, false, "omit"),
            None,
        )
        .unwrap()
        .0;
        assert_eq!(weighted_blocks[0], expanded_blocks[0]);
        assert_eq!(weighted_blocks[1], expanded_blocks[1]);

        let incomplete = Dataset::new(
            "mcnemar.missing",
            "Incomplete pairs",
            4,
            vec![
                Column::new(
                    "before",
                    ColumnData::Bool(vec![Some(false), Some(false), Some(true), None]),
                )
                .unwrap(),
                Column::new(
                    "after",
                    ColumnData::Bool(vec![Some(false), Some(true), Some(false), Some(true)]),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        assert!(run_mcnemar(
            &incomplete,
            &request(&incomplete),
            &options(true, false, "fail"),
            None
        )
        .is_err());
    }

    #[test]
    fn mcnemar_is_cancellable_and_rejects_nonbinary_inputs() {
        let dataset = known_pairs();
        let cancelled = std::sync::atomic::AtomicBool::new(true);
        assert!(run_mcnemar(
            &dataset,
            &request(&dataset),
            &options(true, false, "omit"),
            Some(&cancelled)
        )
        .is_err());
        let multi = Dataset::new(
            "mcnemar.nonbinary",
            "Nonbinary",
            3,
            vec![
                Column::new("before", ColumnData::I64(vec![Some(1), Some(2), Some(3)]))
                    .unwrap()
                    .with_measure(stat_data::Measure::Nominal),
                Column::new("after", ColumnData::I64(vec![Some(1), Some(2), Some(3)]))
                    .unwrap()
                    .with_measure(stat_data::Measure::Nominal),
            ],
        )
        .unwrap();
        assert!(run_mcnemar(
            &multi,
            &request(&multi),
            &options(true, false, "omit"),
            None
        )
        .is_err());
    }
}
