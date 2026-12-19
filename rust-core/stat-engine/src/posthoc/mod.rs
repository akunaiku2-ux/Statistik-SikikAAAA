//! Pairwise post-hoc comparisons after a one-way independent-groups design.
//! Inputs use the common pooled within-group variance; unequal variances are not
//! repaired by a multiple-testing adjustment and require a heteroscedastic test.

mod bonferroni;
mod tukey;

use std::sync::atomic::AtomicBool;

use stat_data::{Dataset, Value};

use crate::{
    category_at, category_cmp, check_cancelled, numeric_value_at, EngineError, MethodOptionValue,
    MethodRequest, ResultBlock, ResultWarning, TableBlock, TableCell, TableColumn,
};

#[derive(Debug, Clone)]
pub(super) struct Group {
    pub label: String,
    pub values: Vec<f64>,
    pub mean: f64,
}

pub(super) fn run(
    dataset: &Dataset,
    request: &MethodRequest,
    options: &std::collections::BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
    tukey: bool,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    let dependent_name = role(request, "dependent")?;
    let group_name = role(request, "group")?;
    if dependent_name == group_name {
        return Err(EngineError::InvalidRequest(
            "dependent and grouping variables must be different".to_owned(),
        ));
    }
    let dependent = dataset
        .column(dependent_name)
        .ok_or_else(|| EngineError::ColumnNotFound(dependent_name.clone()))?;
    let group_col = dataset
        .column(group_name)
        .ok_or_else(|| EngineError::ColumnNotFound(group_name.clone()))?;
    if group_col.measure() == stat_data::Measure::Scale {
        return Err(EngineError::InvalidRequest(format!(
            "column {} must be nominal or ordinal",
            group_col.name()
        )));
    }
    let alpha = match options.get("alpha") {
        None => 0.05,
        Some(MethodOptionValue::Number(v)) if *v > 0.0 && *v < 1.0 && v.is_finite() => *v,
        _ => {
            return Err(EngineError::InvalidRequest(
                "alpha must be a finite number strictly between 0 and 1".to_owned(),
            ))
        }
    };
    let na_action = match options.get("na_action") {
        None => "omit",
        Some(MethodOptionValue::String(v)) if v == "fail" || v == "omit" => v.as_str(),
        _ => {
            return Err(EngineError::InvalidRequest(
                "na_action must be either fail or omit".to_owned(),
            ))
        }
    };
    let mut levels: Vec<Value> = Vec::new();
    let mut groups: Vec<Group> = Vec::new();
    let mut missing = 0usize;
    for row in 0..dataset.row_count() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let (Some(y), Some(level)) = (
            numeric_value_at(dependent, row)?,
            category_at(group_col, row),
        ) else {
            missing += 1;
            continue;
        };
        let index = match levels.iter().position(|v| category_cmp(v, &level).is_eq()) {
            Some(i) => i,
            None => {
                if levels.len() >= 50 {
                    return Err(EngineError::InvalidRequest(
                        "post-hoc comparisons support at most 50 groups".to_owned(),
                    ));
                }
                levels.push(level);
                groups.push(Group {
                    label: crate::category_label(group_col, &levels[levels.len() - 1]),
                    values: Vec::new(),
                    mean: 0.0,
                });
                groups.len() - 1
            }
        };
        groups[index].values.push(y);
    }
    if missing > 0 && na_action == "fail" {
        return Err(EngineError::InvalidRequest(format!(
            "{missing} rows contain missing values; use na_action=omit to exclude them"
        )));
    }
    if groups.len() < 2 {
        return Err(EngineError::InvalidRequest(
            "post-hoc comparisons require at least two observed groups".to_owned(),
        ));
    }
    for (i, group) in groups.iter_mut().enumerate() {
        if group.values.len() < 2 {
            return Err(EngineError::InvalidRequest(format!(
                "group {} requires at least two valid observations",
                group.label
            )));
        }
        let scale = group.values.iter().map(|x| x.abs()).fold(0.0_f64, f64::max);
        group.mean = if scale == 0.0 {
            0.0
        } else {
            scale
                * (group.values.iter().map(|x| x / scale).sum::<f64>() / group.values.len() as f64)
        };
        if !group.mean.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index: i });
        }
    }
    let n: usize = groups.iter().map(|g| g.values.len()).sum();
    let df = n
        .checked_sub(groups.len())
        .filter(|v| *v > 0)
        .ok_or_else(|| {
            EngineError::InvalidRequest(
                "positive pooled within-group degrees of freedom are required".to_owned(),
            )
        })? as f64;
    let mut pooled_ss = 0.0;
    for (i, group) in groups.iter().enumerate() {
        check_cancelled(cancelled)?;
        pooled_ss += group
            .values
            .iter()
            .map(|x| (x - group.mean).powi(2))
            .sum::<f64>();
        if !pooled_ss.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index: i });
        }
    }
    let mse = pooled_ss / df;
    if !mse.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    if mse == 0.0 {
        return Err(EngineError::InvalidRequest(
            "pairwise inference is undefined when pooled within-group variance is zero".to_owned(),
        ));
    }
    if tukey {
        tukey::calculate(&groups, mse, df, alpha)
    } else {
        bonferroni::calculate(&groups, mse, df, alpha)
    }
    .map(|table| {
        let mut warnings = Vec::new();
        if missing > 0 {
            warnings.push(ResultWarning {
                code: "W_LISTWISE_DELETION".to_owned(),
                message_id: format!("{missing} baris dengan nilai hilang dikeluarkan."),
                message_en: format!("{missing} rows with missing values were omitted."),
            });
        }
        (vec![ResultBlock::Table(table)], warnings)
    })
}

fn role<'a>(request: &'a MethodRequest, key: &str) -> Result<&'a String, EngineError> {
    request
        .roles
        .get(key)
        .and_then(|v| v.first())
        .ok_or_else(|| EngineError::InvalidRequest(format!("required role {key} is missing")))
}

pub(super) fn pair_table(rows: Vec<Vec<TableCell>>, title: &str, id: &str) -> TableBlock {
    TableBlock {
        id: id.to_owned(), title: title.to_owned(),
        columns: vec![
            col("group_a", "Group A", "text"), col("group_b", "Group B", "text"),
            col("difference", "Mean difference", "number"), col("se", "Std. error", "number"),
            col("lower", "CI lower", "number"), col("upper", "CI upper", "number"),
            col("statistic", "Statistic", "number"), col("p_adjusted", "Adjusted p", "number"),
        ],
        rows,
        notes: vec!["Independent groups and a common within-group variance are assumed. Pairwise family is all unique group pairs.".to_owned()],
    }
}
fn col(key: &str, label: &str, format: &str) -> TableColumn {
    TableColumn {
        key: key.to_owned(),
        label: label.to_owned(),
        align: if format == "text" { "left" } else { "right" }.to_owned(),
        format: format.to_owned(),
        decimals: 6,
    }
}

pub(super) fn normal_cdf(x: f64) -> f64 {
    // Abramowitz-Stegun 7.1.26; absolute error below 7.5e-8.
    let z = x.abs();
    let t = 1.0 / (1.0 + 0.2316419 * z);
    let d = 0.3989422804014327 * (-z * z / 2.0).exp();
    let tail = d
        * t
        * (0.319381530
            + t * (-0.356563782 + t * (1.781477937 + t * (-1.821255978 + t * 1.330274429))));
    if x >= 0.0 {
        1.0 - tail
    } else {
        tail
    }
}

pub(super) fn studentized_range_cdf(q: f64, groups: usize, df: f64) -> f64 {
    if q <= 0.0 {
        return 0.0;
    }
    // The exact range probability conditional on the chi-square scale, integrated
    // over that scale with composite Simpson quadrature. This directly evaluates
    // the studentized-range definition and avoids an unverified table interpolation.
    let mut x_n = (80.0 + 12.0 * df.sqrt()).ceil().clamp(240.0, 4096.0) as usize;
    if x_n % 2 == 1 {
        x_n += 1;
    }
    let xmax = (df + 14.0 * (2.0 * df).sqrt() + 40.0).max(80.0);
    let hx = xmax / x_n as f64;
    let shape = df * 0.5;
    let log_norm = -shape * 2.0_f64.ln() - crate::log_gamma(shape);
    let mut sum = 0.0;
    for i in 0..=x_n {
        let x = hx * i as f64;
        let density = if i == 0 {
            if shape == 1.0 {
                0.5
            } else {
                0.0
            }
        } else {
            ((shape - 1.0) * x.ln() - x * 0.5 + log_norm).exp()
        };
        let conditional = range_normal_cdf(q * (x / df).sqrt(), groups);
        let weight = if i == 0 || i == x_n {
            1.0
        } else if i % 2 == 0 {
            2.0
        } else {
            4.0
        };
        sum += weight * density * conditional;
    }
    (sum * hx / 3.0).clamp(0.0, 1.0)
}
fn range_normal_cdf(q: f64, groups: usize) -> f64 {
    // P(max Z - min Z <= q) = k integral phi(x)[Phi(x+q)-Phi(x)]^(k-1) dx.
    let n = 160usize;
    let lo = -8.0;
    let h = 16.0 / n as f64;
    let mut sum = 0.0;
    for i in 0..=n {
        let x = lo + h * i as f64;
        let phi = 0.3989422804014327 * (-0.5 * x * x).exp();
        let delta = (normal_cdf(x + q) - normal_cdf(x)).max(0.0);
        let y = groups as f64 * phi * delta.powi((groups - 1) as i32);
        sum += (if i == 0 || i == n {
            1.0
        } else if i % 2 == 0 {
            2.0
        } else {
            4.0
        }) * y;
    }
    (sum * h / 3.0).clamp(0.0, 1.0)
}

pub(super) fn range_quantile(prob: f64, groups: usize, df: f64) -> f64 {
    let mut lo = 0.0;
    let mut hi = 4.0;
    while studentized_range_cdf(hi, groups, df) < prob && hi < 1e4 {
        hi *= 2.0;
    }
    for _ in 0..48 {
        let mid = (lo + hi) * 0.5;
        if studentized_range_cdf(mid, groups, df) < prob {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) * 0.5
}

#[cfg(test)]
mod distribution_tests {
    use super::{range_quantile, studentized_range_cdf};

    #[test]
    fn studentized_range_matches_reference_quantile_for_three_groups() {
        let q = range_quantile(0.95, 3, 9.0);
        assert!((q - 3.948).abs() < 0.002, "q={q}");
        assert!((studentized_range_cdf(q, 3, 9.0) - 0.95).abs() < 1e-10);
    }
}
