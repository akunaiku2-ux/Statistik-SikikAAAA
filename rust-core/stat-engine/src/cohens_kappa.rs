use std::sync::atomic::AtomicBool;

use stat_data::{Column, DataType, Dataset, Measure, Value, MAX_FREQUENCY_WEIGHT_TOTAL};

use super::{
    category_at, category_cmp, category_label, check_cancelled, dataset_frequency_weights,
    EngineError, MethodOptionValue, MethodRequest, ResultBlock, ResultWarning, TableBlock,
    TableCell,
};

const MAX_CATEGORIES: usize = 64;

/// Cohen's chance-corrected agreement coefficient for two categorical ratings.
pub(super) fn run_cohens_kappa(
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
            "Cohen's kappa requires two different rating variables".to_owned(),
        ));
    }
    let first = categorical_column(dataset, first_name)?;
    let second = categorical_column(dataset, second_name)?;
    if first.data_type() != second.data_type() {
        return Err(EngineError::InvalidRequest(
            "Cohen's kappa ratings must use the same underlying category data type".to_owned(),
        ));
    }
    let weighting = match options.get("weighting") {
        Some(MethodOptionValue::String(value))
            if value == "none" || value == "linear" || value == "quadratic" =>
        {
            value.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "weighting must be none, linear, or quadratic".to_owned(),
            ))
        }
    };
    if weighting != "none"
        && (first.measure() != Measure::Ordinal || second.measure() != Measure::Ordinal)
    {
        return Err(EngineError::InvalidRequest(
            "linear and quadratic weighted kappa require both rating variables to be ordinal"
                .to_owned(),
        ));
    }
    if weighting != "none" && first.data_type() == DataType::Str {
        return Err(EngineError::InvalidRequest(
            "weighted kappa for string categories requires explicit order metadata, which is not available; use numeric ordinal codes or weighting=none".to_owned(),
        ));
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
    let weights = dataset_frequency_weights(dataset, cancelled)?;

    let mut levels = Vec::<Value>::new();
    for row in 0..dataset.row_count() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        if matches!(weights.as_ref(), Some(w) if !matches!(w.get(row).copied().flatten(), Some(n) if n > 0))
        {
            continue;
        }
        let (Some(a), Some(b)) = (category_at(first, row), category_at(second, row)) else {
            continue;
        };
        add_level(&mut levels, a)?;
        add_level(&mut levels, b)?;
    }
    levels.sort_by(category_cmp);
    if levels.len() < 2 {
        return Err(EngineError::InvalidRequest(
            "Cohen's kappa requires at least two observed categories in complete rating pairs"
                .to_owned(),
        ));
    }
    let cell_count = levels
        .len()
        .checked_mul(levels.len())
        .filter(|count| *count <= MAX_CATEGORIES * MAX_CATEGORIES)
        .ok_or_else(|| {
            EngineError::InvalidRequest("kappa table exceeds the 4096-cell limit".to_owned())
        })?;
    let mut counts = vec![0_u64; cell_count];
    let mut total = 0_u64;
    let mut dropped = 0_usize;
    for row in 0..dataset.row_count() {
        if row & 255 == 0 {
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
        let i = level_index(&levels, &first_value)?;
        let j = level_index(&levels, &second_value)?;
        let index = i * levels.len() + j;
        counts[index] = counts[index]
            .checked_add(weight)
            .filter(|n| *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
            .ok_or_else(|| {
                EngineError::InvalidRequest("kappa cell count exceeds supported count".to_owned())
            })?;
        total = total
            .checked_add(weight)
            .filter(|n| *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
            .ok_or_else(|| {
                EngineError::InvalidRequest("effective N exceeds supported count".to_owned())
            })?;
    }
    if na_action == "fail" && dropped > 0 {
        return Err(EngineError::InvalidRequest(format!(
            "{dropped} incomplete or unusable rating pairs found; use na_action=omit to exclude them"
        )));
    }
    if total == 0 {
        return Err(EngineError::EmptySample);
    }

    let category_count = levels.len();
    let mut row_totals = vec![0_u64; category_count];
    let mut column_totals = vec![0_u64; category_count];
    for i in 0..category_count {
        for j in 0..category_count {
            let count = counts[i * category_count + j];
            row_totals[i] = row_totals[i].checked_add(count).ok_or_else(|| {
                EngineError::InvalidRequest("kappa row total overflow".to_owned())
            })?;
            column_totals[j] = column_totals[j].checked_add(count).ok_or_else(|| {
                EngineError::InvalidRequest("kappa column total overflow".to_owned())
            })?;
        }
    }

    let n = total as f64;
    let mut observed_agreement = 0.0;
    let mut expected_agreement = 0.0;
    for i in 0..category_count {
        for j in 0..category_count {
            if (i * category_count + j) & 255 == 0 {
                check_cancelled(cancelled)?;
            }
            let agreement_weight = agreement_weight(i, j, category_count, weighting);
            observed_agreement += agreement_weight * counts[i * category_count + j] as f64 / n;
            expected_agreement +=
                agreement_weight * row_totals[i] as f64 * column_totals[j] as f64 / (n * n);
        }
    }
    let kappa = if 1.0 - expected_agreement > f64::EPSILON {
        Some((observed_agreement - expected_agreement) / (1.0 - expected_agreement))
    } else {
        None
    };

    let mut table_columns = vec![super::table_column("rating_first", first_name, "text", 0)];
    for (j, level) in levels.iter().enumerate() {
        table_columns.push(super::table_column(
            &format!("rating_second_{j}"),
            &category_label(second, level),
            "int",
            0,
        ));
    }
    table_columns.push(super::table_column("total", "Total", "int", 0));
    let mut table_rows = Vec::new();
    for (i, level) in levels.iter().enumerate() {
        let mut cells = vec![TableCell::Text(category_label(first, level))];
        for j in 0..category_count {
            cells.push(TableCell::Integer(count_as_usize(
                counts[i * category_count + j],
            )?));
        }
        cells.push(TableCell::Integer(count_as_usize(row_totals[i])?));
        table_rows.push(cells);
    }
    let mut totals_row = vec![TableCell::Text("Total".to_owned())];
    for count in &column_totals {
        totals_row.push(TableCell::Integer(count_as_usize(*count)?));
    }
    totals_row.push(TableCell::Integer(count_as_usize(total)?));
    table_rows.push(totals_row);
    let counts_block = TableBlock {
        id: "general.crosstabs.cohens_kappa.counts".to_owned(),
        title: format!("Paired rating counts: {first_name} × {second_name}"),
        columns: table_columns,
        rows: table_rows,
        notes: vec![
            "Rows and columns use ascending typed category order; frequency weights are interpreted as replicated paired ratings.".to_owned(),
        ],
    };
    let summary_block = TableBlock {
        id: "general.crosstabs.cohens_kappa".to_owned(),
        title: "Cohen's kappa agreement".to_owned(),
        columns: vec![
            super::table_column("n", "Usable pairs", "int", 0),
            super::table_column("observed_agreement", "Observed agreement", "num", 8),
            super::table_column("chance_agreement", "Chance-expected agreement", "num", 8),
            super::table_column("kappa", "Cohen's kappa", "num", 8),
            super::table_column("weighting", "Weighting", "text", 0),
        ],
        rows: vec![vec![
            TableCell::Integer(count_as_usize(total)?),
            TableCell::Number(Some(observed_agreement)),
            TableCell::Number(Some(expected_agreement)),
            TableCell::Number(kappa),
            TableCell::Text(weighting.to_owned()),
        ]],
        notes: vec![
            "Kappa is (observed agreement − chance-expected agreement) / (1 − chance-expected agreement). Linear/quadratic weighting is available only for ordinal inputs; category order is ascending typed value. No inferential test or confidence interval is reported.".to_owned(),
            format!("{dropped} incomplete or unusable rating pairs omitted."),
        ],
    };

    let mut warnings = Vec::new();
    if dropped > 0 {
        warnings.push(ResultWarning {
            code: "W_LISTWISE_DELETION".to_owned(),
            message_id: format!("{dropped} pasangan penilaian tidak lengkap dikeluarkan."),
            message_en: format!("{dropped} incomplete rating pairs were excluded listwise."),
        });
    }
    if kappa.is_none() {
        warnings.push(ResultWarning {
            code: "W_KAPPA_UNDEFINED".to_owned(),
            message_id: "Kappa tidak terdefinisi karena kesepakatan harapan sama dengan satu."
                .to_owned(),
            message_en: "Kappa is undefined because chance-expected agreement equals one."
                .to_owned(),
        });
    }
    check_cancelled(cancelled)?;
    Ok((
        vec![
            ResultBlock::Table(counts_block),
            ResultBlock::Table(summary_block),
        ],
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
            "role {key} requires exactly one column"
        )));
    }
    Ok(values[0].as_str())
}

fn categorical_column<'a>(dataset: &'a Dataset, name: &str) -> Result<&'a Column, EngineError> {
    let column = dataset
        .column(name)
        .ok_or_else(|| EngineError::ColumnNotFound(name.to_owned()))?;
    if !matches!(column.measure(), Measure::Nominal | Measure::Ordinal) {
        return Err(EngineError::InvalidRequest(format!(
            "Cohen's kappa requires nominal or ordinal ratings; {name} is {:?}",
            column.measure()
        )));
    }
    Ok(column)
}

fn add_level(levels: &mut Vec<Value>, value: Value) -> Result<(), EngineError> {
    if levels
        .iter()
        .any(|level| category_cmp(level, &value).is_eq())
    {
        return Ok(());
    }
    if levels.len() >= MAX_CATEGORIES {
        return Err(EngineError::InvalidRequest(format!(
            "Cohen's kappa supports at most {MAX_CATEGORIES} categories"
        )));
    }
    levels
        .try_reserve(1)
        .map_err(|_| EngineError::AllocationFailed)?;
    levels.push(value);
    Ok(())
}

fn level_index(levels: &[Value], value: &Value) -> Result<usize, EngineError> {
    levels
        .iter()
        .position(|level| category_cmp(level, value).is_eq())
        .ok_or_else(|| EngineError::InvalidRequest("rating category lookup failed".to_owned()))
}

fn agreement_weight(i: usize, j: usize, categories: usize, weighting: &str) -> f64 {
    if weighting == "none" {
        return if i == j { 1.0 } else { 0.0 };
    }
    let distance = i.abs_diff(j) as f64 / (categories - 1) as f64;
    match weighting {
        "linear" => 1.0 - distance,
        "quadratic" => 1.0 - distance * distance,
        _ => 0.0,
    }
}

fn count_as_usize(value: u64) -> Result<usize, EngineError> {
    usize::try_from(value).map_err(|_| {
        EngineError::InvalidRequest("kappa count exceeds this platform's integer range".to_owned())
    })
}
