use stat_engine::{fit_ols, summarize_numeric};
use stat_linalg::Matrix;

/// Portable deterministic smoke cases for the current summary and OLS entry
/// points. The repository's R fixtures are generated at CI time and are not
/// consumed here; this is not an oracle differential test.
#[test]
fn neutral_oracle_summary_and_ols_smoke_cases() {
    let summary = summarize_numeric(&[
        Some(1.0),
        Some(2.0),
        Some(4.0),
        Some(5.0),
        Some(7.0),
        Some(8.0),
    ])
    .expect("finite sample should summarize");
    assert_eq!(summary.n, 6);
    assert_eq!(summary.missing, 0);
    assert!((summary.mean - 4.5).abs() <= 1.0e-12);
    assert!((summary.median - 4.5).abs() <= 1.0e-12);

    let predictors = Matrix::new(4, 1, vec![0.0, 1.0, 2.0, 3.0])
        .expect("fixture predictor matrix should be valid");
    let fit = fit_ols(&predictors, &[1.0, 3.0, 5.0, 7.0], true)
        .expect("full-rank fixture design should fit");
    assert!((fit.coefficients[0] - 1.0).abs() <= 1.0e-12);
    assert!((fit.coefficients[1] - 2.0).abs() <= 1.0e-12);
    assert!((fit.r_squared.expect("positive response variance") - 1.0).abs() <= 1.0e-12);
}
