use std::sync::atomic::AtomicBool;

use stat_data::{Column, Dataset, Measure, Value, MAX_FREQUENCY_WEIGHT_TOTAL};

use super::{
    category_at, category_cmp, category_label, check_cancelled, dataset_frequency_weights, gamma_q,
    EngineError, MethodOptionValue, MethodRequest, ResultBlock, ResultWarning, TableBlock,
    TableCell,
};

/// Classical Cochran–Mantel–Haenszel test for a series of stratified 2×2 tables.
pub(super) fn run_mantel_haenszel(
    dataset: &Dataset,
    request: &MethodRequest,
    options: &std::collections::BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    check_cancelled(cancelled)?;
    let row_name = one_role(request, "rows")?;
    let col_name = one_role(request, "columns")?;
    let strata_name = one_role(request, "strata")?;
    if row_name == col_name || row_name == strata_name || col_name == strata_name {
        return Err(EngineError::InvalidRequest(
            "rows, columns, and strata must be three different variables".to_owned(),
        ));
    }
    let row_column = get_categorical(dataset, row_name, "row")?;
    let col_column = get_categorical(dataset, col_name, "column")?;
    let strata_column = get_categorical(dataset, strata_name, "stratum")?;
    let continuity = match options.get("continuity") {
        Some(MethodOptionValue::Boolean(value)) => *value,
        _ => {
            return Err(EngineError::InvalidRequest(
                "continuity option must be boolean".to_owned(),
            ));
        }
    };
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
    let weights = dataset_frequency_weights(dataset, cancelled)?;
    let mut row_levels = Vec::<Value>::new();
    let mut col_levels = Vec::<Value>::new();
    let mut strata_levels = Vec::<Value>::new();
    let mut dropped = 0usize;
    for i in 0..dataset.row_count() {
        if i & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        if matches!(weights.as_ref(), Some(w) if !matches!(w.get(i).copied().flatten(), Some(n) if n > 0))
        {
            continue;
        }
        let (Some(r), Some(c), Some(s)) = (
            category_at(row_column, i),
            category_at(col_column, i),
            category_at(strata_column, i),
        ) else {
            continue;
        };
        add_level(&mut row_levels, r, 2)?;
        add_level(&mut col_levels, c, 2)?;
        add_level(&mut strata_levels, s, 64)?;
    }
    row_levels.sort_by(category_cmp);
    col_levels.sort_by(category_cmp);
    strata_levels.sort_by(category_cmp);
    if row_levels.len() != 2 || col_levels.len() != 2 {
        return Err(EngineError::InvalidRequest(
            "Mantel–Haenszel requires exactly two observed categories in both rows and columns"
                .to_owned(),
        ));
    }
    if strata_levels.len() < 2 {
        return Err(EngineError::InvalidRequest(
            "Mantel–Haenszel requires at least two observed strata".to_owned(),
        ));
    }

    let mut tables = vec![[0_u64; 4]; strata_levels.len()];
    let mut effective_n = 0_u64;
    for i in 0..dataset.row_count() {
        if i & 255 == 0 {
            check_cancelled(cancelled)?;
        }
        let weight = match weights.as_ref() {
            Some(w) => match w[i] {
                Some(0) => continue,
                Some(n) => n,
                None => {
                    dropped += 1;
                    continue;
                }
            },
            None => 1,
        };
        let (Some(r), Some(c), Some(s)) = (
            category_at(row_column, i),
            category_at(col_column, i),
            category_at(strata_column, i),
        ) else {
            dropped += 1;
            continue;
        };
        let ri = level_index(&row_levels, &r)?;
        let ci = level_index(&col_levels, &c)?;
        let si = level_index(&strata_levels, &s)?;
        let index = ri * 2 + ci;
        tables[si][index] = tables[si][index]
            .checked_add(weight)
            .filter(|n| *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
            .ok_or_else(|| {
                EngineError::InvalidRequest("stratum cell count exceeds supported count".to_owned())
            })?;
        effective_n = effective_n
            .checked_add(weight)
            .filter(|n| *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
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

    let mut score = 0.0;
    let mut variance = 0.0;
    let mut numerator = 0.0;
    let mut denominator = 0.0;
    let mut informative_strata = 0usize;
    for (i, cells) in tables.iter().enumerate() {
        if i & 63 == 0 {
            check_cancelled(cancelled)?;
        }
        let [a, b, c, d] = *cells;
        let n = a + b + c + d;
        if n == 0 {
            continue;
        }
        let nf = n as f64;
        let r0 = (a + b) as f64;
        let r1 = (c + d) as f64;
        let c0 = (a + c) as f64;
        let c1 = (b + d) as f64;
        score += a as f64 - r0 * c0 / nf;
        if n > 1 {
            variance += r0 * r1 * c0 * c1 / (nf * nf * (nf - 1.0));
        }
        numerator += a as f64 * d as f64 / nf;
        denominator += b as f64 * c as f64 / nf;
        if r0 > 0.0 && r1 > 0.0 && c0 > 0.0 && c1 > 0.0 {
            informative_strata += 1;
        }
    }
    if variance <= 0.0 && score.abs() > 1e-12 {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let adjusted_score = if continuity {
        (score.abs() - 0.5).max(0.0)
    } else {
        score.abs()
    };
    let statistic = if variance > 0.0 {
        adjusted_score * adjusted_score / variance
    } else {
        0.0
    };
    let p_value = gamma_q(0.5, statistic * 0.5)
        .filter(|p| p.is_finite())
        .ok_or(EngineError::NonFiniteIntermediate { index: 1 })?;
    let common_odds_ratio = (denominator > 0.0).then_some(numerator / denominator);

    let mut stratum_rows = Vec::new();
    for (i, cells) in tables.iter().enumerate() {
        let [a, b, c, d] = *cells;
        stratum_rows.push(vec![
            TableCell::Text(category_label(strata_column, &strata_levels[i])),
            TableCell::Integer(count_as_usize(a)?),
            TableCell::Integer(count_as_usize(b)?),
            TableCell::Integer(count_as_usize(c)?),
            TableCell::Integer(count_as_usize(d)?),
            TableCell::Integer(count_as_usize(a + b + c + d)?),
        ]);
    }
    let detail = TableBlock {
        id: "general.crosstabs.mantel_haenszel.strata".to_owned(),
        title: format!("Stratified 2×2 counts: {row_name} × {col_name} by {strata_name}"),
        columns: vec![
            super::table_column("stratum", strata_name, "text", 0),
            super::table_column(
                "row0_col0",
                &format!(
                    "{} × {}",
                    category_label(row_column, &row_levels[0]),
                    category_label(col_column, &col_levels[0])
                ),
                "int",
                0,
            ),
            super::table_column(
                "row0_col1",
                &format!(
                    "{} × {}",
                    category_label(row_column, &row_levels[0]),
                    category_label(col_column, &col_levels[1])
                ),
                "int",
                0,
            ),
            super::table_column(
                "row1_col0",
                &format!(
                    "{} × {}",
                    category_label(row_column, &row_levels[1]),
                    category_label(col_column, &col_levels[0])
                ),
                "int",
                0,
            ),
            super::table_column(
                "row1_col1",
                &format!(
                    "{} × {}",
                    category_label(row_column, &row_levels[1]),
                    category_label(col_column, &col_levels[1])
                ),
                "int",
                0,
            ),
            super::table_column("total", "Total", "int", 0),
        ],
        rows: stratum_rows,
        notes: vec![
            "Rows and columns use ascending typed category order; zero-count observed strata are retained."
                .to_owned(),
        ],
    };
    let summary = TableBlock {
        id: "general.crosstabs.mantel_haenszel".to_owned(),
        title: "Cochran–Mantel–Haenszel test and common odds ratio".to_owned(),
        columns: vec![
            super::table_column("n", "Usable N", "int", 0),
            super::table_column("strata", "Observed strata", "int", 0),
            super::table_column("informative_strata", "Informative strata", "int", 0),
            super::table_column("statistic", "CMH chi-square", "num", 8),
            super::table_column("df", "df", "int", 0),
            super::table_column("p_value", "p-value", "p", 8),
            super::table_column("common_odds_ratio", "MH common odds ratio", "num", 8),
            super::table_column("continuity", "Continuity correction", "text", 0),
        ],
        rows: vec![vec![
            TableCell::Integer(count_as_usize(effective_n)?),
            TableCell::Integer(strata_levels.len()),
            TableCell::Integer(informative_strata),
            TableCell::Number(Some(statistic)),
            TableCell::Integer(1),
            TableCell::Number(Some(p_value)),
            TableCell::Number(common_odds_ratio),
            TableCell::Text(if continuity { "Yes" } else { "No" }.to_owned()),
        ]],
        notes: vec![
            "CMH statistic tests conditional independence across strata under a common-odds-ratio model; the estimate is the Mantel–Haenszel weighted common odds ratio. No homogeneity test or confidence interval is included."
                .to_owned(),
            format!(
                "Signed score = {score:.8}; positive values indicate excess row-category-0/column-category-0 concordance relative to independence. {dropped} incomplete rows omitted."
            ),
        ],
    };
    let mut warnings = Vec::new();
    if dropped > 0 {
        warnings.push(ResultWarning {
            code: "W_LISTWISE_DELETION".to_owned(),
            message_id: format!("{dropped} baris dengan nilai hilang dikeluarkan."),
            message_en: format!("{dropped} rows with missing values were excluded listwise."),
        });
    }
    if informative_strata < 2 {
        warnings.push(ResultWarning {
            code: "W_FEW_INFORMATIVE_STRATA".to_owned(),
            message_id: "Kurang dari dua strata memiliki margin nondegenerat; interpretasikan inferensi dengan hati-hati."
                .to_owned(),
            message_en: "Fewer than two strata have non-degenerate margins; interpret inference cautiously."
                .to_owned(),
        });
    }
    check_cancelled(cancelled)?;
    Ok((
        vec![ResultBlock::Table(detail), ResultBlock::Table(summary)],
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

fn get_categorical<'a>(
    dataset: &'a Dataset,
    name: &str,
    role: &str,
) -> Result<&'a Column, EngineError> {
    let column = dataset
        .column(name)
        .ok_or_else(|| EngineError::ColumnNotFound(name.to_owned()))?;
    if !matches!(column.measure(), Measure::Nominal | Measure::Ordinal) {
        return Err(EngineError::InvalidRequest(format!(
            "Mantel–Haenszel {role} variable {name} must be nominal or ordinal"
        )));
    }
    Ok(column)
}

fn add_level(levels: &mut Vec<Value>, value: Value, max: usize) -> Result<(), EngineError> {
    if levels.iter().any(|v| category_cmp(v, &value).is_eq()) {
        return Ok(());
    }
    if levels.len() >= max {
        return Err(EngineError::InvalidRequest(format!(
            "category count exceeds the limit of {max}"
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
        .position(|v| category_cmp(v, value).is_eq())
        .ok_or_else(|| EngineError::InvalidRequest("category lookup failed".to_owned()))
}

fn count_as_usize(value: u64) -> Result<usize, EngineError> {
    usize::try_from(value).map_err(|_| {
        EngineError::InvalidRequest(
            "Mantel–Haenszel count exceeds this platform's integer range".to_owned(),
        )
    })
}
