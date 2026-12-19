//! Tukey-Kramer all-pairs procedure based on the studentized-range distribution.
use super::{pair_table, range_quantile, studentized_range_cdf, Group};
use crate::{EngineError, TableCell};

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
    let critical = range_quantile(1.0 - alpha, groups.len(), df);
    let mut rows = Vec::with_capacity(m);
    for i in 0..groups.len() {
        for j in i + 1..groups.len() {
            let a = &groups[i];
            let b = &groups[j];
            let difference = a.mean - b.mean;
            // Tukey-Kramer standard error for q=(mean difference)/sqrt(MSE/2*(1/n_i+1/n_j)).
            let se =
                (mse * 0.5 * (1.0 / a.values.len() as f64 + 1.0 / b.values.len() as f64)).sqrt();
            let q = difference.abs() / se;
            let p = (1.0 - studentized_range_cdf(q, groups.len(), df)).clamp(0.0, 1.0);
            let lower = difference - critical * se;
            let upper = difference + critical * se;
            if !difference.is_finite()
                || !se.is_finite()
                || !q.is_finite()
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
                TableCell::Number(Some(q)),
                TableCell::Number(Some(p)),
            ]);
        }
    }
    Ok(pair_table(
        rows,
        "Tukey-Kramer honestly significant differences",
        "tukey_pairwise",
    ))
}
