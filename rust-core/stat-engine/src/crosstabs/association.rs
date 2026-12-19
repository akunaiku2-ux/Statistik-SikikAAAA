//! Pearson, Fisher-exact, and ordinal association analysis for cross-tabulations.

use std::sync::atomic::AtomicBool;

use stat_data::{Dataset, Value, MAX_FREQUENCY_WEIGHT_TOTAL};

use super::super::{
    category_at, category_cmp, category_label, check_cancelled, dataset_frequency_weights, gamma_q,
    log_gamma, table_column, EngineError, MethodRequest, ResultBlock, ResultWarning, TableBlock,
    TableCell,
};

const MAX_CROSSTAB_CATEGORIES: usize = 64;

pub(crate) fn run_crosstabs(
    dataset: &Dataset,
    request: &MethodRequest,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    let row_name = request
        .roles
        .get("rows")
        .and_then(|v| v.first())
        .ok_or_else(|| EngineError::InvalidRequest("rows role is required".to_owned()))?;
    let col_name = request
        .roles
        .get("columns")
        .and_then(|v| v.first())
        .ok_or_else(|| EngineError::InvalidRequest("columns role is required".to_owned()))?;
    if row_name == col_name {
        return Err(EngineError::InvalidRequest(
            "rows and columns must be different variables".to_owned(),
        ));
    }
    let row_col = dataset
        .column(row_name)
        .ok_or_else(|| EngineError::ColumnNotFound(row_name.clone()))?;
    let col_col = dataset
        .column(col_name)
        .ok_or_else(|| EngineError::ColumnNotFound(col_name.clone()))?;
    for col in [row_col, col_col] {
        if col.measure() == stat_data::Measure::Scale {
            return Err(EngineError::InvalidRequest(format!(
                "column {} must be nominal or ordinal",
                col.name()
            )));
        }
    }
    let weights = dataset_frequency_weights(dataset, cancelled)?;
    let mut row_levels: Vec<Value> = Vec::new();
    let mut col_levels: Vec<Value> = Vec::new();
    let mut dropped = 0usize;
    let mut n = 0u64;
    for i in 0..dataset.row_count() {
        if i & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let weight = match weights.as_ref() {
            Some(w) => match w[i] {
                Some(v) if v > 0 => v,
                Some(_) => continue,
                None => {
                    dropped += 1;
                    continue;
                }
            },
            None => 1,
        };
        let (Some(rv), Some(cv)) = (category_at(row_col, i), category_at(col_col, i)) else {
            dropped += 1;
            continue;
        };
        add_category(&mut row_levels, rv)?;
        add_category(&mut col_levels, cv)?;
        n = n
            .checked_add(weight)
            .filter(|v| *v <= MAX_FREQUENCY_WEIGHT_TOTAL)
            .ok_or_else(|| {
                EngineError::InvalidRequest(
                    "effective crosstab N exceeds supported count".to_owned(),
                )
            })?;
    }
    if n == 0 {
        return Err(EngineError::EmptySample);
    }
    if row_levels.len() < 2 || col_levels.len() < 2 {
        return Err(EngineError::InvalidRequest(
            "both variables need at least two observed categories".to_owned(),
        ));
    }
    let cells_n = row_levels
        .len()
        .checked_mul(col_levels.len())
        .filter(|v| *v <= 4096)
        .ok_or_else(|| {
            EngineError::InvalidRequest("crosstab exceeds the 4096-cell limit".to_owned())
        })?;
    let mut counts = vec![0u64; cells_n];
    let mut rt = vec![0u64; row_levels.len()];
    let mut ct = vec![0u64; col_levels.len()];
    for i in 0..dataset.row_count() {
        if i & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let weight = match weights.as_ref() {
            Some(w) => match w[i] {
                Some(v) if v > 0 => v,
                _ => continue,
            },
            None => 1,
        };
        let (Some(rv), Some(cv)) = (category_at(row_col, i), category_at(col_col, i)) else {
            continue;
        };
        let r = row_levels
            .iter()
            .position(|v| category_cmp(v, &rv).is_eq())
            .ok_or_else(|| EngineError::InvalidRequest("row category lookup failed".to_owned()))?;
        let c = col_levels
            .iter()
            .position(|v| category_cmp(v, &cv).is_eq())
            .ok_or_else(|| {
                EngineError::InvalidRequest("column category lookup failed".to_owned())
            })?;
        let ix = r * col_levels.len() + c;
        counts[ix] = counts[ix]
            .checked_add(weight)
            .ok_or_else(|| EngineError::InvalidRequest("cell count overflow".to_owned()))?;
        rt[r] = rt[r]
            .checked_add(weight)
            .ok_or_else(|| EngineError::InvalidRequest("row total overflow".to_owned()))?;
        ct[c] = ct[c]
            .checked_add(weight)
            .ok_or_else(|| EngineError::InvalidRequest("column total overflow".to_owned()))?;
    }
    let mut expected = Vec::with_capacity(cells_n);
    let mut chi = 0.0;
    let mut sparse = 0usize;
    for (r, row_total) in rt.iter().enumerate() {
        for (c, col_total) in ct.iter().enumerate() {
            let e = *row_total as f64 * *col_total as f64 / n as f64;
            if e < 5.0 {
                sparse += 1;
            }
            let d = counts[r * col_levels.len() + c] as f64 - e;
            chi += d * d / e;
            expected.push(e);
        }
    }
    let df = (rt.len() - 1) * (ct.len() - 1);
    let p = gamma_q(df as f64 / 2.0, chi / 2.0)
        .filter(|value| value.is_finite())
        .ok_or(EngineError::NonFiniteIntermediate { index: 0 })?;
    let v = (chi / (n as f64 * (rt.len().min(ct.len()) - 1) as f64)).sqrt();
    let cc = (chi / (chi + n as f64)).sqrt();
    let fisher = if rt.len() == 2 && ct.len() == 2 && n <= 1_000_000 {
        fisher_2x2(&counts, n, cancelled)?
    } else {
        None
    };
    let ordinal = row_col.measure() == stat_data::Measure::Ordinal
        && col_col.measure() == stat_data::Measure::Ordinal;
    let (gamma, somers) = if ordinal {
        ordinal_stats(&counts, rt.len(), ct.len(), cancelled)?
    } else {
        (None, None)
    };
    let mut count_columns = vec![table_column("row_category", row_name, "text", 0)];
    for (i, level) in col_levels.iter().enumerate() {
        count_columns.push(table_column(
            &format!("column_{i}"),
            &category_label(col_col, level),
            "num",
            0,
        ));
    }
    count_columns.push(table_column("total", "Total", "num", 0));
    let mut count_rows = Vec::new();
    for (r, level) in row_levels.iter().enumerate() {
        let mut cells = vec![TableCell::Text(category_label(row_col, level))];
        for c in 0..col_levels.len() {
            cells.push(TableCell::Number(Some(
                counts[r * col_levels.len() + c] as f64,
            )));
        }
        cells.push(TableCell::Number(Some(rt[r] as f64)));
        count_rows.push(cells);
    }
    let mut totals = vec![TableCell::Text("Total".to_owned())];
    totals.extend(ct.iter().map(|v| TableCell::Number(Some(*v as f64))));
    totals.push(TableCell::Number(Some(n as f64)));
    count_rows.push(totals);
    let mut detail_rows = Vec::with_capacity(cells_n);
    for r in 0..rt.len() {
        for c in 0..ct.len() {
            let ix = r * ct.len() + c;
            let obs = counts[ix] as f64;
            detail_rows.push(vec![
                TableCell::Text(category_label(row_col, &row_levels[r])),
                TableCell::Text(category_label(col_col, &col_levels[c])),
                TableCell::Number(Some(obs)),
                TableCell::Number(Some(expected[ix])),
                TableCell::Number(Some(obs / rt[r] as f64 * 100.0)),
                TableCell::Number(Some(obs / ct[c] as f64 * 100.0)),
                TableCell::Number(Some(obs / n as f64 * 100.0)),
            ]);
        }
    }
    let stats_rows = vec![
        vec![
            TableCell::Text("Pearson chi-square".into()),
            TableCell::Number(Some(chi)),
            TableCell::Integer(df),
            TableCell::Number(Some(p)),
        ],
        vec![
            TableCell::Text("Fisher exact (two-sided)".into()),
            TableCell::Number(None),
            TableCell::Number(None),
            TableCell::Number(fisher),
        ],
        vec![
            TableCell::Text("Cramer's V".into()),
            TableCell::Number(Some(v)),
            TableCell::Integer(0),
            TableCell::Number(None),
        ],
        vec![
            TableCell::Text("Contingency coefficient".into()),
            TableCell::Number(Some(cc)),
            TableCell::Integer(0),
            TableCell::Number(None),
        ],
        vec![
            TableCell::Text("Goodman-Kruskal gamma".into()),
            TableCell::Number(gamma),
            TableCell::Integer(0),
            TableCell::Number(None),
        ],
        vec![
            TableCell::Text("Somers' D (column | row)".into()),
            TableCell::Number(somers),
            TableCell::Integer(0),
            TableCell::Number(None),
        ],
    ];
    let counts_block = TableBlock {
        id: "crosstabs.counts".into(),
        title: format!("Cross-tabulation: {row_name} × {col_name}"),
        columns: count_columns,
        rows: count_rows,
        notes: vec![if weights.is_some() {
            "Active frequency weights are interpreted as replicated case counts without row expansion.".into()
        } else {
            "Unweighted observed case counts; totals use listwise-complete cases.".into()
        }],
    };
    let details_block = TableBlock {
        id: "crosstabs.cells".into(),
        title: "Observed and expected cell details".into(),
        columns: vec![
            table_column("row_category", row_name, "text", 0),
            table_column("column_category", col_name, "text", 0),
            table_column("observed", "Observed", "num", 0),
            table_column("expected", "Expected", "num", 6),
            table_column("row_percent", "Row %", "num", 4),
            table_column("column_percent", "Column %", "num", 4),
            table_column("total_percent", "Total %", "num", 4),
        ],
        rows: detail_rows,
        notes: vec!["Percentages use the row, column, or grand total respectively.".into()],
    };
    let statistics_block = TableBlock {
        id: "crosstabs.association".into(),
        title: "Association statistics".into(),
        columns: vec![
            table_column("statistic", "Statistic", "text", 0),
            table_column("value", "Value", "num", 8),
            table_column("df", "df", "int", 0),
            table_column("p_value", "p-value", "p", 8),
        ],
        rows: stats_rows,
        notes: vec![
            "Pearson p-value uses the asymptotic chi-square distribution. Fisher's two-sided conditional probability-ordering test is limited to 2x2 tables with N ≤ 1,000,000 and support width ≤ 200,000.".into(),
            "Cramer's V is uncorrected; contingency coefficient is sqrt(chi-square/(chi-square+N)).".into(),
            if ordinal {
                "Ordinal association uses ascending typed category order; Somers' D treats columns as the dependent outcome.".into()
            } else {
                "Gamma and Somers' D are null unless both variables are ordinal.".into()
            },
        ],
    };
    let blocks = vec![
        ResultBlock::Table(counts_block),
        ResultBlock::Table(details_block),
        ResultBlock::Table(statistics_block),
    ];
    let mut warnings = Vec::new();
    if dropped > 0 {
        warnings.push(ResultWarning {
            code: "W_LISTWISE_DELETION".into(),
            message_id: format!("{dropped} baris dengan nilai hilang dikeluarkan."),
            message_en: format!("{dropped} rows with missing values were excluded listwise."),
        });
    }
    if rt.len() == 2 && ct.len() == 2 && fisher.is_none() && n <= 1_000_000 {
        warnings.push(ResultWarning {
            code: "W_FISHER_SUPPORT_LIMIT".to_owned(),
            message_id: "Uji Fisher eksak tidak dihitung karena rentang tabel yang mungkin melampaui batas komputasi.".to_owned(),
            message_en: "Fisher's exact test was not computed because the feasible table support exceeds the computational limit.".to_owned(),
        });
    }
    if rt.len() == 2 && ct.len() == 2 && n > 1_000_000 {
        warnings.push(ResultWarning {
            code: "W_FISHER_SAMPLE_LIMIT".to_owned(),
            message_id: "Uji Fisher eksak tidak dihitung karena ukuran sampel melampaui batas komputasi.".to_owned(),
            message_en: "Fisher's exact test was not computed because the sample exceeds the computational limit.".to_owned(),
        });
    }
    if sparse > 0 {
        warnings.push(ResultWarning {
            code: "W_CHI_SQUARE_EXPECTED_LT5".into(),
            message_id: format!("{sparse} sel memiliki frekuensi harapan di bawah 5."),
            message_en: format!(
                "{sparse} cells have expected counts below 5; the chi-square approximation may be inaccurate."
            ),
        });
    }
    check_cancelled(cancelled)?;
    Ok((blocks, warnings))
}

fn fisher_2x2(
    counts: &[u64],
    n: u64,
    cancelled: Option<&AtomicBool>,
) -> Result<Option<f64>, EngineError> {
    if counts.len() != 4 || n == 0 || n > 1_000_000 {
        return Ok(None);
    }
    let Some(row_total) = counts[0].checked_add(counts[1]) else {
        return Ok(None);
    };
    let Some(column_total) = counts[0].checked_add(counts[2]) else {
        return Ok(None);
    };
    let lower = row_total.saturating_sub(n - column_total);
    let upper = row_total.min(column_total);
    if upper - lower > 200_000 {
        return Ok(None);
    }
    let log_probability = |x: u64| {
        log_gamma(column_total as f64 + 1.0)
            - log_gamma(x as f64 + 1.0)
            - log_gamma((column_total - x) as f64 + 1.0)
            + log_gamma((n - column_total) as f64 + 1.0)
            - log_gamma((row_total - x) as f64 + 1.0)
            - log_gamma((n - column_total - (row_total - x)) as f64 + 1.0)
            - log_gamma(n as f64 + 1.0)
            + log_gamma(row_total as f64 + 1.0)
            + log_gamma((n - row_total) as f64 + 1.0)
    };
    let observed_log_probability = log_probability(counts[0]);
    let mut probability = 0.0;
    for (index, x) in (lower..=upper).enumerate() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let candidate_log_probability = log_probability(x);
        if candidate_log_probability <= observed_log_probability + 1e-12 {
            probability += candidate_log_probability.exp();
        }
    }
    Ok(probability
        .is_finite()
        .then_some(probability.clamp(0.0, 1.0)))
}

fn ordinal_stats(
    counts: &[u64],
    rows: usize,
    columns: usize,
    cancelled: Option<&AtomicBool>,
) -> Result<(Option<f64>, Option<f64>), EngineError> {
    let mut concordant = 0.0;
    let mut discordant = 0.0;
    let mut column_totals = vec![0u64; columns];
    for row in 0..rows {
        check_cancelled(cancelled)?;
        for column in 0..columns {
            let count = counts[row * columns + column];
            column_totals[column] = column_totals[column].checked_add(count).ok_or_else(|| {
                EngineError::InvalidRequest("ordinal column total overflow".to_owned())
            })?;
            for prior_row in 0..row {
                for prior_column in 0..columns {
                    let pair = count as f64 * counts[prior_row * columns + prior_column] as f64;
                    if prior_column < column {
                        concordant += pair;
                    } else if prior_column > column {
                        discordant += pair;
                    }
                }
            }
        }
    }
    let comparable = concordant + discordant;
    let gamma = (comparable > 0.0).then(|| (concordant - discordant) / comparable);
    let tied_outcome = column_totals
        .iter()
        .enumerate()
        .map(|(column, total)| {
            let all_pairs = *total as f64 * (*total as f64 - 1.0) / 2.0;
            let same_cell_pairs = (0..rows)
                .map(|row| {
                    let count = counts[row * columns + column] as f64;
                    count * (count - 1.0) / 2.0
                })
                .sum::<f64>();
            all_pairs - same_cell_pairs
        })
        .sum::<f64>();
    let denominator = comparable + tied_outcome;
    let somers_d = (denominator > 0.0).then(|| (concordant - discordant) / denominator);
    Ok((gamma, somers_d))
}

fn add_category(levels: &mut Vec<Value>, value: Value) -> Result<(), EngineError> {
    if levels.iter().any(|v| category_cmp(v, &value).is_eq()) {
        return Ok(());
    }
    if levels.len() >= MAX_CROSSTAB_CATEGORIES {
        return Err(EngineError::InvalidRequest(
            "crosstab variable exceeds the 64-category limit".into(),
        ));
    }
    levels
        .try_reserve(1)
        .map_err(|_| EngineError::AllocationFailed)?;
    levels.push(value);
    levels.sort_by(category_cmp);
    Ok(())
}
