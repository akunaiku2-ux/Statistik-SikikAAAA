//! Bonferroni-adjusted pooled-variance pairwise t comparisons.
use super::{pair_table, Group};
use crate::{regularized_incomplete_beta, student_t_quantile, EngineError, TableCell};

pub(super) fn calculate(
    groups: &[Group],
    mse: f64,
    df: f64,
    alpha: f64,
) -> Result<crate::TableBlock, EngineError> {
    let m = groups
        .len()
        .checked_mul(groups.len() - 1)
        .and_then(|x| x.checked_div(2))
        .ok_or(EngineError::AllocationFailed)?;
    let adjusted_tail = alpha / (2.0 * m as f64);
    let critical = student_t_quantile(1.0 - adjusted_tail, df);
    let mut rows = Vec::with_capacity(m);
    for i in 0..groups.len() {
        for j in i + 1..groups.len() {
            let a = &groups[i];
            let b = &groups[j];
            let difference = a.mean - b.mean;
            let se = (mse * (1.0 / a.values.len() as f64 + 1.0 / b.values.len() as f64)).sqrt();
            let t = difference.abs() / se;
            let x = df / (df + t * t);
            let p = regularized_incomplete_beta(x, df * 0.5, 0.5).clamp(0.0, 1.0);
            let lower = difference - critical * se;
            let upper = difference + critical * se;
            if !difference.is_finite()
                || !se.is_finite()
                || !t.is_finite()
                || !lower.is_finite()
                || !upper.is_finite()
            {
                return Err(EngineError::NonFiniteIntermediate { index: rows.len() });
            }
            rows.push(vec![
                TableCell::Text(a.label.clone()),
                TableCell::Text(b.label.clone()),
                TableCell::Number(Some(difference)),
                TableCell::Number(Some(se)),
                TableCell::Number(Some(difference - critical * se)),
                TableCell::Number(Some(difference + critical * se)),
                TableCell::Number(Some(t)),
                TableCell::Number(Some((p * m as f64).min(1.0))),
            ]);
        }
    }
    Ok(pair_table(
        rows,
        "Bonferroni-adjusted pairwise comparisons",
        "bonferroni_pairwise",
    ))
}
