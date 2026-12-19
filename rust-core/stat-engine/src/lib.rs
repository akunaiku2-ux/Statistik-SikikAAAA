//! Typed statistical calculations for the StatForge core.
//!
//! The engine implements numeric descriptives, categorical cross-tabulation,
//! categorical cross-tabulation, normality and variance-assumption tests, and
//! ordinary least squares over dependency-free `stat-linalg` and `stat-data`;
//! remaining catalogue methods are added incrementally.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::sync::atomic::{AtomicBool, Ordering};

use stat_data::{Column, ColumnData, DataError, Dataset, Value, MAX_FREQUENCY_WEIGHT_TOTAL};
use stat_linalg::{LinalgError, Matrix};

mod anderson_darling;
mod brown_forsythe;
mod cochran_q;
mod cohens_kappa;
mod frequencies;
mod lilliefors;
mod lilliefors_critical_values;
mod mantel_haenszel;
mod mcnemar;
mod registry;

use anderson_darling::run_anderson_darling;
use brown_forsythe::run_brown_forsythe;
use cochran_q::run_cochran_q;
use cohens_kappa::run_cohens_kappa;
use frequencies::run_frequencies;
use lilliefors::run_lilliefors;
use mantel_haenszel::run_mantel_haenszel;
use mcnemar::run_mcnemar;

pub use registry::{
    method_catalog, method_descriptor, method_ids, CompatibilityProfile, MethodDescriptor,
    MethodOptionDescriptor, MethodOptionKind, MethodOptionValue, MethodPriority,
    MethodReferenceDescriptor, MethodSlot, MethodStatus, ANOVA_ONEWAY_ID, ANOVA_TWOWAY_ID,
    ANDERSON_DARLING_ID, BARTLETT_ID, BROWN_FORSYTHE_ID, COCHRAN_Q_ID, COHENS_KAPPA_ID,
    CRONBACH_ALPHA_ID, CROSSTABS_ASSOCIATION_ID, DESCRIPTIVES_EXPLORE_ID,
    DESCRIPTIVES_FREQUENCIES_ID, DESCRIPTIVES_SUMMARY_ID, KENDALL_ID, LEVENE_ID, LILLIEFORS_ID,
    MANN_WHITNEY_ID, MANTEL_HAENSZEL_ID, MCNEMAR_ID, OLS_ID,
    PARTIAL_CORR_ID, PEARSON_ID, SHAPIRO_WILK_ID, SPEARMAN_ID, TTEST_INDEPENDENT_ID,
    TTEST_ONE_SAMPLE_ID, TTEST_PAIRED_ID, WILCOXON_ID,
};

/// Human-readable English identifiers are kept separate from bridge JSON
/// messages until the v1 error serializer is implemented.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineError {
    EmptySample,
    NumericColumnRequired(String),
    UnknownMethod(String),
    MethodNotImplemented(String),
    UnsupportedProfile {
        method_id: String,
        profile: String,
    },
    InvalidRequest(String),
    ColumnNotFound(String),
    NonFiniteInput {
        index: usize,
    },
    NonFiniteIntermediate {
        index: usize,
    },
    ResponseLengthMismatch {
        expected: usize,
        actual: usize,
    },
    TooFewObservations {
        observations: usize,
        parameters: usize,
    },
    NoPredictors,
    AllocationFailed,
    Cancelled,
    Linalg(LinalgError),
}

impl Display for EngineError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptySample => f.write_str("no non-missing observations are available"),
            Self::NumericColumnRequired(name) => {
                write!(f, "column {name} must contain numeric values")
            }
            Self::UnknownMethod(method_id) => write!(f, "unknown method id: {method_id}"),
            Self::MethodNotImplemented(method_id) => {
                write!(f, "method is planned but not implemented: {method_id}")
            }
            Self::UnsupportedProfile { method_id, profile } => write!(
                f,
                "profile {profile} is not supported for method {method_id}"
            ),
            Self::InvalidRequest(message) => write!(f, "invalid request: {message}"),
            Self::ColumnNotFound(name) => write!(f, "column not found: {name}"),
            Self::NonFiniteInput { index } => {
                write!(f, "input at observation {index} is not finite")
            }
            Self::NonFiniteIntermediate { index } => {
                write!(f, "non-finite calculation at index {index}")
            }
            Self::ResponseLengthMismatch { expected, actual } => write!(
                f,
                "response has {actual} values; design has {expected} rows"
            ),
            Self::TooFewObservations {
                observations,
                parameters,
            } => write!(
                f,
                "OLS requires more observations ({observations}) than parameters ({parameters})"
            ),
            Self::NoPredictors => f.write_str("OLS requires at least one predictor"),
            Self::AllocationFailed => f.write_str("unable to allocate statistical result storage"),
            Self::Cancelled => f.write_str("analysis was cancelled"),
            Self::Linalg(error) => Display::fmt(error, f),
        }
    }
}

impl Error for EngineError {}

impl From<LinalgError> for EngineError {
    fn from(error: LinalgError) -> Self {
        match error {
            LinalgError::Cancelled => Self::Cancelled,
            error => Self::Linalg(error),
        }
    }
}

pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Numeric summary for one variable. Quantiles use Hyndman-Fan type 7
/// interpolation; standard deviation is the sample estimate (`n - 1`).
#[derive(Debug, Clone, PartialEq)]
pub struct DescriptiveSummary {
    pub n: usize,
    pub missing: usize,
    pub mean: f64,
    pub sample_std_dev: Option<f64>,
    pub standard_error_mean: Option<f64>,
    /// Adjusted Fisher-Pearson sample skewness; undefined below n=3 or at zero variance.
    pub skewness: Option<f64>,
    /// Bias-corrected excess kurtosis; undefined below n=4 or at zero variance.
    pub excess_kurtosis: Option<f64>,
    /// Normal-theory standard errors for skewness and excess kurtosis.
    pub standard_error_skewness: Option<f64>,
    pub standard_error_excess_kurtosis: Option<f64>,
    /// Two-sided 95% Student-t confidence interval for the population mean.
    pub mean_ci_95: Option<(f64, f64)>,
    pub min: f64,
    pub q1: f64,
    pub median: f64,
    pub q3: f64,
    pub max: f64,
    pub iqr: f64,
}

#[derive(Debug, Clone, Copy, Default)]
struct OnlineMoments {
    n: f64,
    mean: f64,
    m2: f64,
    m3: f64,
    m4: f64,
}

#[derive(Debug, Clone, Copy)]
struct MomentDiagnostics {
    skewness: Option<f64>,
    excess_kurtosis: Option<f64>,
    standard_error_skewness: Option<f64>,
    standard_error_excess_kurtosis: Option<f64>,
}

impl OnlineMoments {
    /// Merge `count` replicated copies of `value` into the central-moment
    /// accumulator without materializing those copies in memory.
    fn add_repeated(&mut self, value: f64, count: u64, index: usize) -> Result<(), EngineError> {
        if count == 0 {
            return Ok(());
        }
        if self.n == 0.0 {
            self.n = count as f64;
            self.mean = value;
            return Ok(());
        }

        let n_a = self.n;
        let n_b = count as f64;
        let n = n_a + n_b;
        let delta = value - self.mean;
        let delta2 = delta * delta;
        let delta3 = delta2 * delta;
        let delta4 = delta2 * delta2;
        let old_m2 = self.m2;
        let old_m3 = self.m3;
        let ratio = n_a * n_b / n;
        let next_m2 = old_m2 + delta2 * ratio;
        let next_m3 =
            old_m3 + delta3 * n_a * n_b * (n_a - n_b) / (n * n) - 3.0 * delta * n_b * old_m2 / n;
        let next_m4 = self.m4
            + delta4 * n_a * n_b * (n_a * n_a - n_a * n_b + n_b * n_b) / (n * n * n)
            + 6.0 * delta2 * n_b * n_b * old_m2 / (n * n)
            - 4.0 * delta * n_b * old_m3 / n;
        let next_mean = self.mean + delta * (n_b / n);
        if !delta.is_finite()
            || !next_mean.is_finite()
            || !next_m2.is_finite()
            || !next_m3.is_finite()
            || !next_m4.is_finite()
        {
            return Err(EngineError::NonFiniteIntermediate { index });
        }
        self.n = n;
        self.mean = next_mean;
        self.m2 = next_m2.max(0.0);
        self.m3 = next_m3;
        self.m4 = next_m4.max(0.0);
        Ok(())
    }

    fn sample_std_dev(self) -> Option<f64> {
        (self.n > 1.0).then(|| (self.m2 / (self.n - 1.0)).sqrt())
    }

    fn diagnostics(self) -> Result<MomentDiagnostics, EngineError> {
        if !self.n.is_finite()
            || !self.m2.is_finite()
            || !self.m3.is_finite()
            || !self.m4.is_finite()
        {
            return Err(EngineError::NonFiniteIntermediate {
                index: self.n as usize,
            });
        }
        let n = self.n;
        let (skewness, excess_kurtosis) = if self.m2 > 0.0 && n > 2.0 {
            let variance = self.m2 / n;
            let g1 = (self.m3 / n) / variance.sqrt().powi(3);
            let skewness = (n * (n - 1.0)).sqrt() / (n - 2.0) * g1;
            let excess_kurtosis = if n > 3.0 {
                let g2 = (self.m4 / n) / (variance * variance) - 3.0;
                Some((n - 1.0) / ((n - 2.0) * (n - 3.0)) * ((n + 1.0) * g2 + 6.0))
            } else {
                None
            };
            if !skewness.is_finite() || excess_kurtosis.is_some_and(|value| !value.is_finite()) {
                return Err(EngineError::NonFiniteIntermediate { index: n as usize });
            }
            (Some(skewness), excess_kurtosis)
        } else {
            (None, None)
        };
        let standard_error_skewness =
            (n > 2.0).then(|| (6.0 * n * (n - 1.0) / ((n - 2.0) * (n + 1.0) * (n + 3.0))).sqrt());
        let standard_error_excess_kurtosis = (n > 3.0).then(|| {
            (24.0 * n * (n - 1.0).powi(2) / ((n - 3.0) * (n - 2.0) * (n + 3.0) * (n + 5.0))).sqrt()
        });
        Ok(MomentDiagnostics {
            skewness,
            excess_kurtosis,
            standard_error_skewness,
            standard_error_excess_kurtosis,
        })
    }
}

fn mean_confidence_interval(
    n: usize,
    mean: f64,
    sample_std_dev: Option<f64>,
) -> Result<Option<(f64, f64)>, EngineError> {
    let Some(std_dev) = sample_std_dev else {
        return Ok(None);
    };
    if std_dev == 0.0 {
        return Ok(Some((mean, mean)));
    }
    let critical = student_t_quantile(0.975, (n - 1) as f64);
    let half_width = critical * std_dev / (n as f64).sqrt();
    let lower = mean - half_width;
    let upper = mean + half_width;
    if !critical.is_finite() || !half_width.is_finite() || !lower.is_finite() || !upper.is_finite()
    {
        return Err(EngineError::NonFiniteIntermediate { index: n });
    }
    Ok(Some((lower, upper)))
}

fn student_t_quantile(probability: f64, degrees_freedom: f64) -> f64 {
    let mut lower = 0.0;
    let mut upper = 1.0;
    while student_t_cdf(upper, degrees_freedom) < probability {
        upper *= 2.0;
    }
    for _ in 0..100 {
        let midpoint = lower + (upper - lower) * 0.5;
        if student_t_cdf(midpoint, degrees_freedom) < probability {
            lower = midpoint;
        } else {
            upper = midpoint;
        }
    }
    lower + (upper - lower) * 0.5
}

fn student_t_cdf(value: f64, degrees_freedom: f64) -> f64 {
    let x = degrees_freedom / (degrees_freedom + value * value);
    let tail = 0.5 * regularized_incomplete_beta(x, degrees_freedom * 0.5, 0.5);
    if value >= 0.0 {
        1.0 - tail
    } else {
        tail
    }
}

fn regularized_incomplete_beta(x: f64, a: f64, b: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let front =
        (log_gamma(a + b) - log_gamma(a) - log_gamma(b) + a * x.ln() + b * (-x).ln_1p()).exp();
    if x < (a + 1.0) / (a + b + 2.0) {
        front * beta_continued_fraction(a, b, x) / a
    } else {
        1.0 - front * beta_continued_fraction(b, a, 1.0 - x) / b
    }
}

fn beta_continued_fraction(a: f64, b: f64, x: f64) -> f64 {
    const MAX_ITERATIONS: usize = 300;
    const EPSILON: f64 = 3.0e-14;
    const FLOOR: f64 = 1.0e-300;
    let qab = a + b;
    let qap = a + 1.0;
    let qam = a - 1.0;
    let mut c = 1.0;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < FLOOR {
        d = FLOOR;
    }
    d = 1.0 / d;
    let mut h = d;
    for m in 1..=MAX_ITERATIONS {
        let m_f = m as f64;
        let m2 = 2.0 * m_f;
        let mut aa = m_f * (b - m_f) * x / ((qam + m2) * (a + m2));
        d = 1.0 + aa * d;
        if d.abs() < FLOOR {
            d = FLOOR;
        }
        c = 1.0 + aa / c;
        if c.abs() < FLOOR {
            c = FLOOR;
        }
        d = 1.0 / d;
        h *= d * c;
        aa = -(a + m_f) * (qab + m_f) * x / ((a + m2) * (qap + m2));
        d = 1.0 + aa * d;
        if d.abs() < FLOOR {
            d = FLOOR;
        }
        c = 1.0 + aa / c;
        if c.abs() < FLOOR {
            c = FLOOR;
        }
        d = 1.0 / d;
        let delta = d * c;
        h *= delta;
        if (delta - 1.0).abs() <= EPSILON {
            break;
        }
    }
    h
}

fn log_gamma(value: f64) -> f64 {
    const COEFFICIENTS: [f64; 8] = [
        676.5203681218851,
        -1259.1392167224028,
        771.3234287776531,
        -176.6150291621406,
        12.507343278686905,
        -0.13857109526572012,
        9.984369578019572e-6,
        1.5056327351493116e-7,
    ];
    if value < 0.5 {
        return std::f64::consts::PI.ln()
            - (std::f64::consts::PI * value).sin().ln()
            - log_gamma(1.0 - value);
    }
    let z = value - 1.0;
    let mut series = 0.9999999999998099;
    for (index, coefficient) in COEFFICIENTS.iter().enumerate() {
        series += coefficient / (z + index as f64 + 1.0);
    }
    let t = z + 7.5;
    0.9189385332046727 + (z + 0.5) * t.ln() - t + series.ln()
}

/// Computes the numeric core of `general.descriptives.summary`.
///
/// `None` represents system-missing data. A present NaN or infinity is rejected
/// instead of being silently omitted or allowed to contaminate the result.
pub fn summarize_numeric(values: &[Option<f64>]) -> Result<DescriptiveSummary, EngineError> {
    summarize_numeric_inner(values, None)
}

/// Computes numeric descriptives with cooperative cancellation checks during
/// scanning, accumulation, and exact quantile sorting.
pub fn summarize_numeric_cancellable(
    values: &[Option<f64>],
    cancelled: &AtomicBool,
) -> Result<DescriptiveSummary, EngineError> {
    summarize_numeric_inner(values, Some(cancelled))
}

fn summarize_numeric_inner(
    values: &[Option<f64>],
    cancelled: Option<&AtomicBool>,
) -> Result<DescriptiveSummary, EngineError> {
    check_cancelled(cancelled)?;
    let mut observed = Vec::new();
    observed
        .try_reserve_exact(values.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut missing = 0usize;

    for (index, value) in values.iter().enumerate() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        match value {
            None => missing += 1,
            Some(number) if !number.is_finite() => {
                return Err(EngineError::NonFiniteInput { index });
            }
            Some(number) => observed.push(*number),
        }
    }
    if observed.is_empty() {
        return Err(EngineError::EmptySample);
    }

    let mut moments = OnlineMoments::default();
    for (index, value) in observed.iter().enumerate() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        moments.add_repeated(*value, 1, index)?;
    }

    sort_f64_cancellable(&mut observed, cancelled)?;
    let min = observed[0];
    let max = observed[observed.len() - 1];
    let q1 = quantile_type7(&observed, 0.25);
    let median = quantile_type7(&observed, 0.50);
    let q3 = quantile_type7(&observed, 0.75);
    let iqr = q3 - q1;
    if !iqr.is_finite() {
        return Err(EngineError::NonFiniteIntermediate {
            index: observed.len(),
        });
    }

    let sample_std_dev = moments.sample_std_dev();
    let diagnostics = moments.diagnostics()?;
    let standard_error_mean =
        sample_std_dev.map(|std_dev| std_dev / (observed.len() as f64).sqrt());
    let mean_ci_95 = mean_confidence_interval(observed.len(), moments.mean, sample_std_dev)?;

    check_cancelled(cancelled)?;
    Ok(DescriptiveSummary {
        n: observed.len(),
        missing,
        mean: moments.mean,
        sample_std_dev,
        standard_error_mean,
        skewness: diagnostics.skewness,
        excess_kurtosis: diagnostics.excess_kurtosis,
        standard_error_skewness: diagnostics.standard_error_skewness,
        standard_error_excess_kurtosis: diagnostics.standard_error_excess_kurtosis,
        mean_ci_95,
        min,
        q1,
        median,
        q3,
        max,
        iqr,
    })
}

/// Computes numeric descriptives for an in-memory numeric column. System and
/// user-defined missing codes are both excluded and reported as missing.
pub fn summarize_column(column: &Column) -> Result<DescriptiveSummary, EngineError> {
    summarize_column_inner(column, None)
}

/// Computes column descriptives with cooperative cancellation checks.
pub fn summarize_column_cancellable(
    column: &Column,
    cancelled: &AtomicBool,
) -> Result<DescriptiveSummary, EngineError> {
    summarize_column_inner(column, Some(cancelled))
}

fn summarize_column_inner(
    column: &Column,
    cancelled: Option<&AtomicBool>,
) -> Result<DescriptiveSummary, EngineError> {
    check_cancelled(cancelled)?;
    match column.data() {
        ColumnData::F64(_) | ColumnData::I64(_) => {
            let values = numeric_values(column, cancelled)?;
            summarize_numeric_inner(&values, cancelled)
        }
        _ => Err(EngineError::NumericColumnRequired(column.name().to_owned())),
    }
}

/// Computes numeric descriptives using integer frequency weights. The returned
/// `n` is the effective replicated-case count; `missing` counts omitted raw
/// rows (missing value or missing weight), not the frequency sum of omissions.
pub fn summarize_column_frequency_weighted(
    column: &Column,
    weights: &[Option<u64>],
) -> Result<DescriptiveSummary, EngineError> {
    summarize_column_frequency_weighted_inner(column, weights, None)
}

/// Cancellable frequency-weighted numeric descriptives.
pub fn summarize_column_frequency_weighted_cancellable(
    column: &Column,
    weights: &[Option<u64>],
    cancelled: &AtomicBool,
) -> Result<DescriptiveSummary, EngineError> {
    summarize_column_frequency_weighted_inner(column, weights, Some(cancelled))
}

fn summarize_column_frequency_weighted_inner(
    column: &Column,
    weights: &[Option<u64>],
    cancelled: Option<&AtomicBool>,
) -> Result<DescriptiveSummary, EngineError> {
    check_cancelled(cancelled)?;
    if !matches!(column.data(), ColumnData::F64(_) | ColumnData::I64(_)) {
        return Err(EngineError::NumericColumnRequired(column.name().to_owned()));
    }
    if weights.len() != column.data().len() {
        return Err(EngineError::InvalidRequest(format!(
            "frequency weights have {} rows; expected {}",
            weights.len(),
            column.data().len()
        )));
    }
    checked_frequency_weight_total(weights)?;

    let mut observed = Vec::new();
    observed
        .try_reserve_exact(weights.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut missing = 0_usize;
    let mut effective_n = 0_u64;
    let mut moments = OnlineMoments::default();

    for (row, weight) in weights.iter().enumerate() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let Some(weight) = *weight else {
            missing += 1;
            continue;
        };
        if weight == 0 {
            continue;
        }
        let Some(value) = numeric_value_at(column, row)? else {
            missing += 1;
            continue;
        };
        effective_n = effective_n
            .checked_add(weight)
            .filter(|total| *total <= MAX_FREQUENCY_WEIGHT_TOTAL)
            .ok_or_else(|| {
                EngineError::InvalidRequest("frequency-weight total exceeds 2^53".to_owned())
            })?;
        moments.add_repeated(value, weight, row)?;
        observed.push((value, weight));
    }
    if effective_n == 0 {
        return Err(EngineError::EmptySample);
    }

    sort_frequency_values_cancellable(&mut observed, cancelled)?;
    let min = observed[0].0;
    let max = observed[observed.len() - 1].0;
    let q1 = frequency_quantile_type7(&observed, effective_n, 0.25)
        .ok_or_else(|| EngineError::InvalidRequest("invalid weighted quartile rank".to_owned()))?;
    let median = frequency_quantile_type7(&observed, effective_n, 0.50)
        .ok_or_else(|| EngineError::InvalidRequest("invalid weighted median rank".to_owned()))?;
    let q3 = frequency_quantile_type7(&observed, effective_n, 0.75)
        .ok_or_else(|| EngineError::InvalidRequest("invalid weighted quartile rank".to_owned()))?;
    let iqr = q3 - q1;
    if !iqr.is_finite() {
        return Err(EngineError::NonFiniteIntermediate {
            index: observed.len(),
        });
    }
    let n = usize::try_from(effective_n).map_err(|_| {
        EngineError::InvalidRequest(
            "effective frequency count exceeds this platform's range".to_owned(),
        )
    })?;
    let sample_std_dev = moments.sample_std_dev();
    let diagnostics = moments.diagnostics()?;
    let standard_error_mean = sample_std_dev.map(|std_dev| std_dev / (effective_n as f64).sqrt());
    let mean_ci_95 = mean_confidence_interval(n, moments.mean, sample_std_dev)?;
    check_cancelled(cancelled)?;
    Ok(DescriptiveSummary {
        n,
        missing,
        mean: moments.mean,
        sample_std_dev,
        standard_error_mean,
        skewness: diagnostics.skewness,
        excess_kurtosis: diagnostics.excess_kurtosis,
        standard_error_skewness: diagnostics.standard_error_skewness,
        standard_error_excess_kurtosis: diagnostics.standard_error_excess_kurtosis,
        mean_ci_95,
        min,
        q1,
        median,
        q3,
        max,
        iqr,
    })
}

fn checked_frequency_weight_total(weights: &[Option<u64>]) -> Result<u64, EngineError> {
    let mut total = 0_u64;
    for (index, weight) in weights.iter().enumerate() {
        if let Some(weight) = weight {
            total = total
                .checked_add(*weight)
                .filter(|total| *total <= MAX_FREQUENCY_WEIGHT_TOTAL)
                .ok_or_else(|| {
                    EngineError::InvalidRequest(format!(
                        "frequency-weight total exceeds 2^53 at row {index}"
                    ))
                })?;
        }
    }
    Ok(total)
}

fn frequency_order_statistic(values: &[(f64, u64)], rank: u64) -> Option<f64> {
    let mut cumulative = 0_u64;
    for (value, weight) in values {
        cumulative = cumulative.checked_add(*weight)?;
        if rank < cumulative {
            return Some(*value);
        }
    }
    None
}

fn frequency_quantile_type7(
    values: &[(f64, u64)],
    effective_n: u64,
    probability: f64,
) -> Option<f64> {
    if effective_n == 0 || values.is_empty() {
        return None;
    }
    if effective_n == 1 {
        return Some(values[0].0);
    }
    let location = (effective_n - 1) as f64 * probability;
    let lower = location.floor() as u64;
    let upper = location.ceil() as u64;
    let low = frequency_order_statistic(values, lower)?;
    if lower == upper {
        return Some(low);
    }
    let high = frequency_order_statistic(values, upper)?;
    let fraction = location - lower as f64;
    let difference = high - low;
    let quantile = if difference.is_finite() {
        low + difference * fraction
    } else {
        low * (1.0 - fraction) + high * fraction
    };
    quantile.is_finite().then_some(quantile)
}

fn sort_frequency_values_cancellable(
    values: &mut [(f64, u64)],
    cancelled: Option<&AtomicBool>,
) -> Result<(), EngineError> {
    check_cancelled(cancelled)?;
    let len = values.len();
    if len < 2 {
        return check_cancelled(cancelled);
    }
    let mut source = Vec::new();
    source
        .try_reserve_exact(len)
        .map_err(|_| EngineError::AllocationFailed)?;
    for (index, value) in values.iter().enumerate() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        source.push(*value);
    }
    let mut target = Vec::new();
    target
        .try_reserve_exact(len)
        .map_err(|_| EngineError::AllocationFailed)?;
    target.resize(len, (0.0, 0));

    let mut run_width = 1_usize;
    loop {
        let mut start = 0_usize;
        while start < len {
            check_cancelled(cancelled)?;
            let middle = start.saturating_add(run_width).min(len);
            let end = middle.saturating_add(run_width).min(len);
            let mut left = start;
            let mut right = middle;
            let mut output = start;
            while left < middle || right < end {
                if output & 1023 == 0 {
                    check_cancelled(cancelled)?;
                }
                let take_left =
                    right >= end || (left < middle && source[left].0 <= source[right].0);
                if take_left {
                    target[output] = source[left];
                    left += 1;
                } else {
                    target[output] = source[right];
                    right += 1;
                }
                output += 1;
            }
            start = end;
        }
        std::mem::swap(&mut source, &mut target);
        if run_width >= len - run_width {
            break;
        }
        run_width *= 2;
    }
    for (index, value) in source.iter().enumerate() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        values[index] = *value;
    }
    check_cancelled(cancelled)
}

fn numeric_values(
    column: &Column,
    cancelled: Option<&AtomicBool>,
) -> Result<Vec<Option<f64>>, EngineError> {
    let mut values = Vec::new();
    values
        .try_reserve_exact(column.data().len())
        .map_err(|_| EngineError::AllocationFailed)?;
    for row in 0..column.data().len() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        values.push(numeric_value_at(column, row)?);
    }
    Ok(values)
}

fn numeric_value_at(column: &Column, row: usize) -> Result<Option<f64>, EngineError> {
    let value = match column.data() {
        ColumnData::F64(values) => match values.get(row).copied().flatten() {
            Some(value) if column.user_missing().contains(&Value::F64(value)) => None,
            Some(value) => Some(value),
            None => None,
        },
        ColumnData::I64(values) => match values.get(row).copied().flatten() {
            Some(value) if column.user_missing().contains(&Value::I64(value)) => None,
            Some(value) => Some(value as f64),
            None => None,
        },
        _ => {
            return Err(EngineError::NumericColumnRequired(column.name().to_owned()));
        }
    };
    if let Some(number) = value {
        if !number.is_finite() {
            return Err(EngineError::NonFiniteInput { index: row });
        }
    }
    Ok(value)
}

fn dataset_frequency_weights(
    dataset: &Dataset,
    cancelled: Option<&AtomicBool>,
) -> Result<Option<Vec<Option<u64>>>, EngineError> {
    let result = match cancelled {
        Some(flag) => dataset.frequency_weights_cancellable(flag),
        None => dataset.frequency_weights(),
    };
    result.map_err(|error| match error {
        DataError::Cancelled => EngineError::Cancelled,
        DataError::AllocationFailed => EngineError::AllocationFailed,
        other => EngineError::InvalidRequest(format!(
            "active frequency-weight configuration is invalid: {other}"
        )),
    })
}

fn sort_f64_cancellable(
    values: &mut [f64],
    cancelled: Option<&AtomicBool>,
) -> Result<(), EngineError> {
    check_cancelled(cancelled)?;
    let len = values.len();
    if len < 2 {
        return check_cancelled(cancelled);
    }

    let mut source = Vec::new();
    source
        .try_reserve_exact(len)
        .map_err(|_| EngineError::AllocationFailed)?;
    for (index, value) in values.iter().enumerate() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        source.push(*value);
    }
    let mut target = Vec::new();
    target
        .try_reserve_exact(len)
        .map_err(|_| EngineError::AllocationFailed)?;
    for index in 0..len {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        target.push(0.0);
    }

    let mut run_width = 1usize;
    loop {
        let mut start = 0usize;
        while start < len {
            check_cancelled(cancelled)?;
            let middle = start.saturating_add(run_width).min(len);
            let end = middle.saturating_add(run_width).min(len);
            let mut left = start;
            let mut right = middle;
            let mut output = start;
            while left < middle || right < end {
                if output & 1023 == 0 {
                    check_cancelled(cancelled)?;
                }
                let take_left = right >= end || (left < middle && source[left] <= source[right]);
                if take_left {
                    target[output] = source[left];
                    left += 1;
                } else {
                    target[output] = source[right];
                    right += 1;
                }
                output += 1;
            }
            start = end;
        }
        std::mem::swap(&mut source, &mut target);
        if run_width >= len - run_width {
            break;
        }
        run_width *= 2;
    }

    for (index, value) in source.iter().enumerate() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        values[index] = *value;
    }
    check_cancelled(cancelled)
}

fn check_cancelled(cancelled: Option<&AtomicBool>) -> Result<(), EngineError> {
    if cancelled.is_some_and(|flag| flag.load(Ordering::Acquire)) {
        Err(EngineError::Cancelled)
    } else {
        Ok(())
    }
}

fn quantile_type7(sorted: &[f64], probability: f64) -> f64 {
    if sorted.len() == 1 {
        return sorted[0];
    }
    let location = (sorted.len() - 1) as f64 * probability;
    let lower = location.floor() as usize;
    let upper = location.ceil() as usize;
    if lower == upper {
        return sorted[lower];
    }
    let fraction = location - lower as f64;
    let low = sorted[lower];
    let high = sorted[upper];
    let difference = high - low;
    if difference.is_finite() {
        low + difference * fraction
    } else {
        low * (1.0 - fraction) + high * fraction
    }
}

/// Ordinary least-squares fit using a thin Householder QR factorization.
#[derive(Debug, Clone, PartialEq)]
pub struct OlsResult {
    pub nobs: usize,
    pub n_parameters: usize,
    pub df_residual: usize,
    pub include_intercept: bool,
    pub coefficients: Vec<f64>,
    pub coefficient_standard_errors: Vec<f64>,
    pub fitted_values: Vec<f64>,
    pub residuals: Vec<f64>,
    pub sse: f64,
    pub tss: f64,
    pub r_squared: Option<f64>,
    pub adjusted_r_squared: Option<f64>,
    pub residual_std_error: f64,
}

/// Fits OLS to a predictor matrix. If `include_intercept` is true, a leading
/// constant column is added; callers must not add a second intercept themselves.
/// Consecutive power columns `x, x², …, xᵈ` are solved in a centered/scaled
/// polynomial basis and their estimates and standard errors are transformed
/// back to the requested raw-power basis.
pub fn fit_ols(
    predictors: &Matrix,
    response: &[f64],
    include_intercept: bool,
) -> Result<OlsResult, EngineError> {
    fit_ols_inner(predictors, response, include_intercept, None)
}

/// Fits OLS while propagating cancellation into QR and checking it during
/// design assembly, diagnostics, and fitted-value loops.
pub fn fit_ols_cancellable(
    predictors: &Matrix,
    response: &[f64],
    include_intercept: bool,
    cancelled: &AtomicBool,
) -> Result<OlsResult, EngineError> {
    fit_ols_inner(predictors, response, include_intercept, Some(cancelled))
}

fn fit_ols_inner(
    predictors: &Matrix,
    response: &[f64],
    include_intercept: bool,
    cancelled: Option<&AtomicBool>,
) -> Result<OlsResult, EngineError> {
    check_cancelled(cancelled)?;
    let nobs = predictors.rows();
    if response.len() != nobs {
        return Err(EngineError::ResponseLengthMismatch {
            expected: nobs,
            actual: response.len(),
        });
    }
    if predictors.cols() == 0 && !include_intercept {
        return Err(EngineError::NoPredictors);
    }
    for (index, value) in response.iter().enumerate() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        if !value.is_finite() {
            return Err(EngineError::NonFiniteInput { index });
        }
    }

    let n_parameters = predictors
        .cols()
        .checked_add(if include_intercept { 1 } else { 0 })
        .ok_or(EngineError::AllocationFailed)?;
    if nobs <= n_parameters {
        return Err(EngineError::TooFewObservations {
            observations: nobs,
            parameters: n_parameters,
        });
    }
    let (coefficients, standard_error_factors, fitted_values, residuals) = if let Some(basis) =
        centered_polynomial_basis(predictors, include_intercept, cancelled)?
    {
        let (basis_coefficients, standard_error_factors) = match cancelled {
            Some(flag) => basis
                .design
                .solve_least_squares_with_standard_error_factors_for_transform_cancellable(
                    response,
                    &basis.coefficient_transform,
                    flag,
                )?,
            None => basis
                .design
                .solve_least_squares_with_standard_error_factors_for_transform(
                    response,
                    &basis.coefficient_transform,
                )?,
        };
        let coefficients =
            transform_coefficients(&basis.coefficient_transform, &basis_coefficients, cancelled)?;
        let (fitted_values, residuals) = fitted_and_residuals_with_product_compensation(
            &basis.design,
            &basis_coefficients,
            response,
            cancelled,
        )?;
        (
            coefficients,
            standard_error_factors,
            fitted_values,
            residuals,
        )
    } else {
        let design_len = nobs
            .checked_mul(n_parameters)
            .ok_or(EngineError::AllocationFailed)?;
        let mut design_values = Vec::new();
        design_values
            .try_reserve_exact(design_len)
            .map_err(|_| EngineError::AllocationFailed)?;

        for row in 0..nobs {
            if row & 1023 == 0 {
                check_cancelled(cancelled)?;
            }
            if include_intercept {
                design_values.push(1.0);
            }
            for col in 0..predictors.cols() {
                if col & 1023 == 0 {
                    check_cancelled(cancelled)?;
                }
                let value = predictors.as_slice()[row * predictors.cols() + col];
                if !value.is_finite() {
                    return Err(EngineError::NonFiniteInput { index: row });
                }
                design_values.push(value);
            }
        }

        let design = Matrix::new(nobs, n_parameters, design_values)?;
        let (coefficients, standard_error_factors) = match cancelled {
            Some(flag) => design
                .solve_least_squares_with_standard_error_factors_cancellable(response, flag)?,
            None => design.solve_least_squares_with_standard_error_factors(response)?,
        };
        let (fitted_values, residuals) =
            fitted_and_residuals(&design, &coefficients, response, cancelled)?;
        (
            coefficients,
            standard_error_factors,
            fitted_values,
            residuals,
        )
    };

    let sse = sum_squares(residuals.iter().copied(), cancelled)?;
    let tss = if include_intercept {
        let mean = online_mean(response, cancelled)?;
        sum_squares(response.iter().map(|value| *value - mean), cancelled)?
    } else {
        sum_squares(response.iter().copied(), cancelled)?
    };
    let r_squared = if tss > 0.0 {
        let value = 1.0 - sse / tss;
        if value.is_finite() {
            Some(value)
        } else {
            return Err(EngineError::NonFiniteIntermediate { index: 0 });
        }
    } else {
        None
    };
    let df_residual = nobs - n_parameters;
    let adjusted_r_squared = r_squared.map(|r2| {
        let numerator_df = if include_intercept { nobs - 1 } else { nobs };
        1.0 - (1.0 - r2) * numerator_df as f64 / df_residual as f64
    });
    if let Some(value) = adjusted_r_squared {
        if !value.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index: 0 });
        }
    }
    let residual_std_error = (sse / df_residual as f64).sqrt();
    if !residual_std_error.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let mut coefficient_standard_errors = Vec::new();
    coefficient_standard_errors
        .try_reserve_exact(standard_error_factors.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    for (index, factor) in standard_error_factors.iter().enumerate() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let standard_error = residual_std_error * factor;
        if !standard_error.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index });
        }
        coefficient_standard_errors.push(standard_error);
    }

    check_cancelled(cancelled)?;
    Ok(OlsResult {
        nobs,
        n_parameters,
        df_residual,
        include_intercept,
        coefficients,
        coefficient_standard_errors,
        fitted_values,
        residuals,
        sse,
        tss,
        r_squared,
        adjusted_r_squared,
        residual_std_error,
    })
}

/// Fits homoskedastic OLS with integer frequency weights. Returned `nobs` and
/// degrees of freedom use the effective replicated-case count; fitted values
/// and residuals contain one entry per positive-weight input row.
pub fn fit_frequency_weighted_ols(
    predictors: &Matrix,
    response: &[f64],
    weights: &[Option<u64>],
    include_intercept: bool,
) -> Result<OlsResult, EngineError> {
    fit_frequency_weighted_ols_inner(predictors, response, weights, include_intercept, None)
}

/// Cancellable frequency-weighted OLS. The weighted QR solve is performed on
/// square-root-scaled rows and does not expand replicated cases in memory.
pub fn fit_frequency_weighted_ols_cancellable(
    predictors: &Matrix,
    response: &[f64],
    weights: &[Option<u64>],
    include_intercept: bool,
    cancelled: &AtomicBool,
) -> Result<OlsResult, EngineError> {
    fit_frequency_weighted_ols_inner(
        predictors,
        response,
        weights,
        include_intercept,
        Some(cancelled),
    )
}

fn fit_frequency_weighted_ols_inner(
    predictors: &Matrix,
    response: &[f64],
    weights: &[Option<u64>],
    include_intercept: bool,
    cancelled: Option<&AtomicBool>,
) -> Result<OlsResult, EngineError> {
    check_cancelled(cancelled)?;
    let raw_rows = predictors.rows();
    if response.len() != raw_rows {
        return Err(EngineError::ResponseLengthMismatch {
            expected: raw_rows,
            actual: response.len(),
        });
    }
    if weights.len() != raw_rows {
        return Err(EngineError::InvalidRequest(format!(
            "frequency weights have {} rows; expected {raw_rows}",
            weights.len()
        )));
    }
    if predictors.cols() == 0 && !include_intercept {
        return Err(EngineError::NoPredictors);
    }
    let effective_n = checked_frequency_weight_total(weights)?;
    if effective_n == 0 {
        return Err(EngineError::EmptySample);
    }
    let n_parameters = predictors
        .cols()
        .checked_add(if include_intercept { 1 } else { 0 })
        .ok_or(EngineError::AllocationFailed)?;
    let effective_n_usize = usize::try_from(effective_n).map_err(|_| {
        EngineError::InvalidRequest(
            "effective frequency count exceeds this platform's range".to_owned(),
        )
    })?;
    let mut positive_rows = 0_usize;
    for (row, weight) in weights.iter().enumerate() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        if weight.is_some_and(|weight| weight > 0) {
            positive_rows += 1;
        }
    }
    if effective_n_usize <= n_parameters || positive_rows < n_parameters {
        return Err(EngineError::TooFewObservations {
            observations: effective_n_usize.min(positive_rows),
            parameters: n_parameters,
        });
    }

    let predictor_len = positive_rows
        .checked_mul(predictors.cols())
        .ok_or(EngineError::AllocationFailed)?;
    let mut predictor_values = Vec::new();
    predictor_values
        .try_reserve_exact(predictor_len)
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut response_values = Vec::new();
    response_values
        .try_reserve_exact(positive_rows)
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut positive_weights = Vec::new();
    positive_weights
        .try_reserve_exact(positive_rows)
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut sqrt_weights = Vec::new();
    sqrt_weights
        .try_reserve_exact(positive_rows)
        .map_err(|_| EngineError::AllocationFailed)?;
    for row in 0..raw_rows {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let Some(weight) = weights[row].filter(|weight| *weight > 0) else {
            continue;
        };
        let outcome = response[row];
        if !outcome.is_finite() {
            return Err(EngineError::NonFiniteInput { index: row });
        }
        for col in 0..predictors.cols() {
            if col & 1023 == 0 {
                check_cancelled(cancelled)?;
            }
            let value = predictors.as_slice()[row * predictors.cols() + col];
            if !value.is_finite() {
                return Err(EngineError::NonFiniteInput { index: row });
            }
            predictor_values.push(value);
        }
        response_values.push(outcome);
        positive_weights.push(weight);
        sqrt_weights.push((weight as f64).sqrt());
    }
    let raw_predictors = Matrix::new(positive_rows, predictors.cols(), predictor_values)?;
    let raw_design = if let Some(basis) =
        centered_polynomial_basis(&raw_predictors, include_intercept, cancelled)?
    {
        let weighted_design = scale_design_rows(&basis.design, &sqrt_weights, cancelled)?;
        let mut weighted_response = Vec::new();
        weighted_response
            .try_reserve_exact(positive_rows)
            .map_err(|_| EngineError::AllocationFailed)?;
        for (row, (value, sqrt_weight)) in response_values.iter().zip(&sqrt_weights).enumerate() {
            if row & 1023 == 0 {
                check_cancelled(cancelled)?;
            }
            weighted_response.push(scale_by_sqrt_weight(*value, *sqrt_weight, row)?);
        }
        let (basis_coefficients, standard_error_factors) = match cancelled {
            Some(flag) => weighted_design
                .solve_least_squares_with_standard_error_factors_for_transform_cancellable(
                    &weighted_response,
                    &basis.coefficient_transform,
                    flag,
                )?,
            None => weighted_design.solve_least_squares_with_standard_error_factors_for_transform(
                &weighted_response,
                &basis.coefficient_transform,
            )?,
        };
        let coefficients =
            transform_coefficients(&basis.coefficient_transform, &basis_coefficients, cancelled)?;
        let (fitted_values, residuals) = fitted_and_residuals_with_product_compensation(
            &basis.design,
            &basis_coefficients,
            &response_values,
            cancelled,
        )?;
        let fit = frequency_weighted_ols_diagnostics(
            effective_n,
            n_parameters,
            include_intercept,
            coefficients,
            standard_error_factors,
            fitted_values,
            residuals,
            &response_values,
            &positive_weights,
            &sqrt_weights,
            cancelled,
        )?;
        return Ok(fit);
    } else {
        let design_len = positive_rows
            .checked_mul(n_parameters)
            .ok_or(EngineError::AllocationFailed)?;
        let mut design_values = Vec::new();
        design_values
            .try_reserve_exact(design_len)
            .map_err(|_| EngineError::AllocationFailed)?;
        for row in 0..positive_rows {
            if row & 1023 == 0 {
                check_cancelled(cancelled)?;
            }
            if include_intercept {
                design_values.push(1.0);
            }
            let start = row * predictors.cols();
            design_values
                .extend_from_slice(&raw_predictors.as_slice()[start..start + predictors.cols()]);
        }
        Matrix::new(positive_rows, n_parameters, design_values)?
    };

    let weighted_design = scale_design_rows(&raw_design, &sqrt_weights, cancelled)?;
    let mut weighted_response = Vec::new();
    weighted_response
        .try_reserve_exact(positive_rows)
        .map_err(|_| EngineError::AllocationFailed)?;
    for (row, (value, sqrt_weight)) in response_values.iter().zip(&sqrt_weights).enumerate() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        weighted_response.push(scale_by_sqrt_weight(*value, *sqrt_weight, row)?);
    }
    let (coefficients, standard_error_factors) = match cancelled {
        Some(flag) => weighted_design.solve_least_squares_with_standard_error_factors_cancellable(
            &weighted_response,
            flag,
        )?,
        None => {
            weighted_design.solve_least_squares_with_standard_error_factors(&weighted_response)?
        }
    };
    let (fitted_values, residuals) =
        fitted_and_residuals(&raw_design, &coefficients, &response_values, cancelled)?;
    frequency_weighted_ols_diagnostics(
        effective_n,
        n_parameters,
        include_intercept,
        coefficients,
        standard_error_factors,
        fitted_values,
        residuals,
        &response_values,
        &positive_weights,
        &sqrt_weights,
        cancelled,
    )
}

fn scale_design_rows(
    design: &Matrix,
    sqrt_weights: &[f64],
    cancelled: Option<&AtomicBool>,
) -> Result<Matrix, EngineError> {
    if design.rows() != sqrt_weights.len() {
        return Err(EngineError::InvalidRequest(
            "frequency weights do not match the design rows".to_owned(),
        ));
    }
    let mut values = Vec::new();
    values
        .try_reserve_exact(design.as_slice().len())
        .map_err(|_| EngineError::AllocationFailed)?;
    for (row, sqrt_weight) in sqrt_weights.iter().copied().enumerate() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        for col in 0..design.cols() {
            let value = design.as_slice()[row * design.cols() + col];
            values.push(scale_by_sqrt_weight(value, sqrt_weight, row)?);
        }
    }
    Matrix::new(design.rows(), design.cols(), values).map_err(EngineError::from)
}

fn scale_by_sqrt_weight(value: f64, sqrt_weight: f64, row: usize) -> Result<f64, EngineError> {
    let scaled = value * sqrt_weight;
    if !scaled.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: row });
    }
    Ok(scaled)
}

#[allow(clippy::too_many_arguments)]
fn frequency_weighted_ols_diagnostics(
    effective_n: u64,
    n_parameters: usize,
    include_intercept: bool,
    coefficients: Vec<f64>,
    standard_error_factors: Vec<f64>,
    fitted_values: Vec<f64>,
    residuals: Vec<f64>,
    response: &[f64],
    weights: &[u64],
    sqrt_weights: &[f64],
    cancelled: Option<&AtomicBool>,
) -> Result<OlsResult, EngineError> {
    let df_residual_u64 = effective_n
        .checked_sub(u64::try_from(n_parameters).map_err(|_| EngineError::AllocationFailed)?)
        .ok_or(EngineError::TooFewObservations {
            observations: usize::try_from(effective_n).unwrap_or(usize::MAX),
            parameters: n_parameters,
        })?;
    let nobs = usize::try_from(effective_n).map_err(|_| {
        EngineError::InvalidRequest(
            "effective frequency count exceeds this platform's range".to_owned(),
        )
    })?;
    let df_residual = usize::try_from(df_residual_u64).map_err(|_| {
        EngineError::InvalidRequest(
            "residual degrees of freedom exceed this platform's range".to_owned(),
        )
    })?;
    let sse = frequency_weighted_sum_squares(&residuals, sqrt_weights, 0.0, cancelled)?;
    let weighted_mean = if include_intercept {
        Some(weighted_online_mean(
            response,
            weights,
            effective_n,
            cancelled,
        )?)
    } else {
        None
    };
    let tss = frequency_weighted_sum_squares(
        response,
        sqrt_weights,
        weighted_mean.unwrap_or(0.0),
        cancelled,
    )?;
    let r_squared = if tss > 0.0 {
        let value = 1.0 - sse / tss;
        if value.is_finite() {
            Some(value)
        } else {
            return Err(EngineError::NonFiniteIntermediate { index: 0 });
        }
    } else {
        None
    };
    let adjusted_r_squared = r_squared.map(|r2| {
        let numerator_df = if include_intercept {
            (effective_n - 1) as f64
        } else {
            effective_n as f64
        };
        1.0 - (1.0 - r2) * numerator_df / df_residual_u64 as f64
    });
    if adjusted_r_squared.is_some_and(|value| !value.is_finite()) {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let residual_std_error = (sse / df_residual_u64 as f64).sqrt();
    if !residual_std_error.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let mut coefficient_standard_errors = Vec::new();
    coefficient_standard_errors
        .try_reserve_exact(standard_error_factors.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    for (index, factor) in standard_error_factors.iter().enumerate() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let standard_error = residual_std_error * factor;
        if !standard_error.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index });
        }
        coefficient_standard_errors.push(standard_error);
    }
    check_cancelled(cancelled)?;
    Ok(OlsResult {
        nobs,
        n_parameters,
        df_residual,
        include_intercept,
        coefficients,
        coefficient_standard_errors,
        fitted_values,
        residuals,
        sse,
        tss,
        r_squared,
        adjusted_r_squared,
        residual_std_error,
    })
}

fn weighted_online_mean(
    values: &[f64],
    weights: &[u64],
    total_weight: u64,
    cancelled: Option<&AtomicBool>,
) -> Result<f64, EngineError> {
    if values.len() != weights.len() || total_weight == 0 {
        return Err(EngineError::InvalidRequest(
            "weighted mean inputs have inconsistent lengths or zero total weight".to_owned(),
        ));
    }
    let mut cumulative = 0_u64;
    let mut mean = 0.0_f64;
    for (row, (value, weight)) in values.iter().zip(weights).enumerate() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        cumulative = cumulative.checked_add(*weight).ok_or_else(|| {
            EngineError::InvalidRequest("frequency-weight total overflow".to_owned())
        })?;
        let delta = *value - mean;
        mean += delta * (*weight as f64 / cumulative as f64);
        if !mean.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index: row });
        }
    }
    if cumulative != total_weight {
        return Err(EngineError::InvalidRequest(
            "weighted mean total does not match the frequency sum".to_owned(),
        ));
    }
    Ok(mean)
}

fn frequency_weighted_sum_squares(
    values: &[f64],
    sqrt_weights: &[f64],
    center: f64,
    cancelled: Option<&AtomicBool>,
) -> Result<f64, EngineError> {
    if values.len() != sqrt_weights.len() {
        return Err(EngineError::InvalidRequest(
            "weighted sum-of-squares inputs have inconsistent lengths".to_owned(),
        ));
    }
    let mut scale = 0.0_f64;
    let mut scaled_sum = 1.0_f64;
    for (row, (value, sqrt_weight)) in values.iter().zip(sqrt_weights).enumerate() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let centered = *value - center;
        let weighted = scale_by_sqrt_weight(centered, *sqrt_weight, row)?;
        let absolute = weighted.abs();
        if absolute == 0.0 {
            continue;
        }
        if scale < absolute {
            let ratio = scale / absolute;
            scaled_sum = 1.0 + scaled_sum * ratio * ratio;
            scale = absolute;
        } else {
            let ratio = absolute / scale;
            scaled_sum += ratio * ratio;
        }
    }
    let result = if scale == 0.0 {
        0.0
    } else {
        scale * scale * scaled_sum
    };
    if !result.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    Ok(result)
}

struct CenteredPolynomialBasis {
    design: Matrix,
    coefficient_transform: Matrix,
}

/// Builds a centered/scaled polynomial basis only when the supplied columns
/// are the consecutive raw powers x, x², …, xᵈ. This narrowly scoped
/// reparameterization avoids changing ordinary multivariate OLS behavior.
fn centered_polynomial_basis(
    predictors: &Matrix,
    include_intercept: bool,
    cancelled: Option<&AtomicBool>,
) -> Result<Option<CenteredPolynomialBasis>, EngineError> {
    let degree = predictors.cols();
    if !include_intercept || degree < 2 {
        return Ok(None);
    }

    let mut minimum = f64::INFINITY;
    let mut maximum = f64::NEG_INFINITY;
    for row in 0..predictors.rows() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let value = predictors.as_slice()[row * degree];
        if !value.is_finite() {
            return Ok(None);
        }
        minimum = minimum.min(value);
        maximum = maximum.max(value);
    }

    // Confirm that every later column is the corresponding power of x. The
    // relative allowance covers the few ulps that differ between power
    // evaluation strategies (for example, repeated multiplication and pow).
    for row in 0..predictors.rows() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let base = predictors.as_slice()[row * degree];
        let mut expected = base;
        for power in 0..degree {
            if power & 1023 == 0 {
                check_cancelled(cancelled)?;
            }
            let actual = predictors.as_slice()[row * degree + power];
            if !actual.is_finite() || !expected.is_finite() {
                return Ok(None);
            }
            let magnitude = actual.abs().max(expected.abs());
            let tolerance = magnitude * (16.0 * f64::EPSILON * (power + 1) as f64);
            if (actual - expected).abs() > tolerance {
                return Ok(None);
            }
            if power + 1 < degree {
                expected *= base;
            }
        }
    }

    let center = minimum * 0.5 + maximum * 0.5;
    if !center.is_finite() {
        return Ok(None);
    }
    let mut maximum_distance = 0.0_f64;
    for row in 0..predictors.rows() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let distance = (predictors.as_slice()[row * degree] - center).abs();
        if !distance.is_finite() {
            return Ok(None);
        }
        maximum_distance = maximum_distance.max(distance);
    }
    if maximum_distance == 0.0 {
        return Ok(None);
    }

    // Keep the transformed powers in a safe range without needlessly
    // rescaling the common low-degree case. A unit scale is important for
    // retaining precision when mapping the fitted basis back to raw powers.
    let safe_radius = (f64::MAX.ln() / (degree as f64 + 1.0)).exp().min(10.0);
    let scale = if maximum_distance < 1.0 {
        maximum_distance
    } else if maximum_distance > safe_radius {
        maximum_distance / safe_radius
    } else {
        1.0
    };
    if !scale.is_finite() || scale <= 0.0 {
        return Ok(None);
    }

    let parameter_count = degree.checked_add(1).ok_or(EngineError::AllocationFailed)?;
    let design_len = predictors
        .rows()
        .checked_mul(parameter_count)
        .ok_or(EngineError::AllocationFailed)?;
    let mut design_values = Vec::new();
    design_values
        .try_reserve_exact(design_len)
        .map_err(|_| EngineError::AllocationFailed)?;
    for row in 0..predictors.rows() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let base = predictors.as_slice()[row * degree];
        let standardized = (base - center) / scale;
        if !standardized.is_finite() {
            return Ok(None);
        }
        let mut value = 1.0_f64;
        for power in 0..parameter_count {
            if power & 1023 == 0 {
                check_cancelled(cancelled)?;
            }
            design_values.push(value);
            if power + 1 < parameter_count {
                value *= standardized;
                if !value.is_finite() {
                    return Ok(None);
                }
            }
        }
    }

    let transform_len = parameter_count
        .checked_mul(parameter_count)
        .ok_or(EngineError::AllocationFailed)?;
    let mut transform_values = Vec::new();
    transform_values
        .try_reserve_exact(transform_len)
        .map_err(|_| EngineError::AllocationFailed)?;
    for index in 0..transform_len {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        transform_values.push(0.0);
    }
    transform_values[0] = 1.0;
    for basis_power in 1..parameter_count {
        check_cancelled(cancelled)?;
        for raw_power in 0..=basis_power {
            if raw_power & 1023 == 0 {
                check_cancelled(cancelled)?;
            }
            let previous_lower = if raw_power == 0 {
                0.0
            } else {
                transform_values[(raw_power - 1) * parameter_count + basis_power - 1]
            };
            let previous_same = if raw_power == basis_power {
                0.0
            } else {
                transform_values[raw_power * parameter_count + basis_power - 1]
            };
            let value = (previous_lower - center * previous_same) / scale;
            if !value.is_finite() {
                return Ok(None);
            }
            transform_values[raw_power * parameter_count + basis_power] = value;
        }
    }

    Ok(Some(CenteredPolynomialBasis {
        design: Matrix::new(predictors.rows(), parameter_count, design_values)?,
        coefficient_transform: Matrix::new(parameter_count, parameter_count, transform_values)?,
    }))
}

fn transform_coefficients(
    transform: &Matrix,
    basis_coefficients: &[f64],
    cancelled: Option<&AtomicBool>,
) -> Result<Vec<f64>, EngineError> {
    let mut coefficients = Vec::new();
    coefficients
        .try_reserve_exact(transform.rows())
        .map_err(|_| EngineError::AllocationFailed)?;
    for row in 0..transform.rows() {
        check_cancelled(cancelled)?;
        let mut value = 0.0_f64;
        let mut compensation = 0.0_f64;
        for (column, coefficient) in basis_coefficients.iter().enumerate() {
            if column & 1023 == 0 {
                check_cancelled(cancelled)?;
            }
            let product = transform.as_slice()[row * transform.cols() + column] * coefficient;
            if !product.is_finite() {
                return Err(EngineError::NonFiniteIntermediate { index: row });
            }
            let adjusted = product - compensation;
            let next = value + adjusted;
            compensation = (next - value) - adjusted;
            value = next;
        }
        if !value.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index: row });
        }
        coefficients.push(value);
    }
    Ok(coefficients)
}

fn fitted_and_residuals(
    design: &Matrix,
    coefficients: &[f64],
    response: &[f64],
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<f64>, Vec<f64>), EngineError> {
    let mut fitted_values = Vec::new();
    let mut residuals = Vec::new();
    fitted_values
        .try_reserve_exact(response.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    residuals
        .try_reserve_exact(response.len())
        .map_err(|_| EngineError::AllocationFailed)?;

    for (row, response_value) in response.iter().enumerate() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let mut fitted = 0.0_f64;
        let mut compensation = 0.0_f64;
        for (col, coefficient) in coefficients.iter().enumerate() {
            if col & 1023 == 0 {
                check_cancelled(cancelled)?;
            }
            let product = design.as_slice()[row * design.cols() + col] * coefficient;
            let adjusted = product - compensation;
            let next = fitted + adjusted;
            compensation = (next - fitted) - adjusted;
            fitted = next;
        }
        let residual = *response_value - fitted;
        if !fitted.is_finite() || !residual.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index: row });
        }
        fitted_values.push(fitted);
        residuals.push(residual);
    }
    Ok((fitted_values, residuals))
}

fn fitted_and_residuals_with_product_compensation(
    design: &Matrix,
    coefficients: &[f64],
    response: &[f64],
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<f64>, Vec<f64>), EngineError> {
    let mut fitted_values = Vec::new();
    let mut residuals = Vec::new();
    fitted_values
        .try_reserve_exact(response.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    residuals
        .try_reserve_exact(response.len())
        .map_err(|_| EngineError::AllocationFailed)?;

    for (row, response_value) in response.iter().enumerate() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let mut fitted = 0.0_f64;
        let mut compensation = 0.0_f64;
        for (col, coefficient) in coefficients.iter().enumerate() {
            if col & 1023 == 0 {
                check_cancelled(cancelled)?;
            }
            let design_value = design.as_slice()[row * design.cols() + col];
            let product = design_value * coefficient;
            if !product.is_finite() {
                return Err(EngineError::NonFiniteIntermediate { index: row });
            }
            let product_error = design_value.mul_add(*coefficient, -product);
            if !product_error.is_finite() {
                return Err(EngineError::NonFiniteIntermediate { index: row });
            }
            add_neumaier_component(&mut fitted, &mut compensation, product, row)?;
            add_neumaier_component(&mut fitted, &mut compensation, product_error, row)?;
        }
        let fitted = fitted + compensation;
        let residual = *response_value - fitted;
        if !fitted.is_finite() || !residual.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index: row });
        }
        fitted_values.push(fitted);
        residuals.push(residual);
    }
    Ok((fitted_values, residuals))
}

fn add_neumaier_component(
    sum: &mut f64,
    compensation: &mut f64,
    value: f64,
    index: usize,
) -> Result<(), EngineError> {
    let next = *sum + value;
    if !next.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index });
    }
    let error = if (*sum).abs() >= value.abs() {
        (*sum - next) + value
    } else {
        (value - next) + *sum
    };
    let next_compensation = *compensation + error;
    if !next_compensation.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index });
    }
    *sum = next;
    *compensation = next_compensation;
    Ok(())
}

fn online_mean(values: &[f64], cancelled: Option<&AtomicBool>) -> Result<f64, EngineError> {
    let mut mean = 0.0_f64;
    for (index, value) in values.iter().enumerate() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        mean += (*value - mean) / (index + 1) as f64;
        if !mean.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index });
        }
    }
    Ok(mean)
}

fn sum_squares(
    values: impl IntoIterator<Item = f64>,
    cancelled: Option<&AtomicBool>,
) -> Result<f64, EngineError> {
    let mut scale = 0.0_f64;
    let mut scaled_sum = 1.0_f64;
    for (index, value) in values.into_iter().enumerate() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        if !value.is_finite() {
            return Err(EngineError::NonFiniteInput { index });
        }
        let absolute = value.abs();
        if absolute == 0.0 {
            continue;
        }
        if scale < absolute {
            let ratio = scale / absolute;
            scaled_sum = 1.0 + scaled_sum * ratio * ratio;
            scale = absolute;
        } else {
            let ratio = absolute / scale;
            scaled_sum += ratio * ratio;
        }
    }
    let result = if scale == 0.0 {
        0.0
    } else {
        scale * scale * scaled_sum
    };
    if !result.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    Ok(result)
}

/// Structural model payload accepted by the v1 request validator. This is a
/// data contract only; it does not imply that a SEM estimator is available.
#[derive(Debug, Clone, PartialEq)]
pub struct SemModelSpecification {
    pub constructs: Vec<SemConstruct>,
    pub paths: Vec<SemPath>,
    pub moderations: Vec<SemModeration>,
    pub layout: BTreeMap<String, SemLayoutPosition>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SemConstruct {
    pub id: String,
    pub name: String,
    pub mode: String,
    pub indicators: Vec<String>,
    pub higher_order: Option<SemHigherOrder>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemHigherOrder {
    pub lower: Vec<String>,
    pub approach: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemPath {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemModeration {
    pub moderator: String,
    pub path_from: String,
    pub path_to: String,
    pub approach: String,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SemLayoutPosition {
    pub x: f64,
    pub y: f64,
}

/// Request payload consumed by the typed engine before JSON/UniFFI adaptation.
#[derive(Debug, Clone, PartialEq)]
pub struct MethodRequest {
    pub method_id: String,
    pub dataset_id: String,
    pub profile: CompatibilityProfile,
    pub roles: BTreeMap<String, Vec<String>>,
    pub options: BTreeMap<String, MethodOptionValue>,
    pub seed: u64,
    /// Optional SEM graph payload. It is parsed and validated at the bridge,
    /// but analysis is rejected until a corresponding estimator is implemented.
    pub model: Option<SemModelSpecification>,
}

impl MethodRequest {
    pub fn new(
        method_id: impl Into<String>,
        dataset_id: impl Into<String>,
        profile: CompatibilityProfile,
    ) -> Self {
        Self {
            method_id: method_id.into(),
            dataset_id: dataset_id.into(),
            profile,
            roles: BTreeMap::new(),
            options: BTreeMap::new(),
            seed: 0,
            model: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MethodResult {
    pub contract: &'static str,
    pub method_id: String,
    pub profile: CompatibilityProfile,
    pub seed: u64,
    pub engine_version: &'static str,
    pub options_effective: BTreeMap<String, MethodOptionValue>,
    pub warnings: Vec<ResultWarning>,
    pub blocks: Vec<ResultBlock>,
    pub references: Vec<ResultReference>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultWarning {
    pub code: String,
    pub message_id: String,
    pub message_en: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResultReference {
    pub id: String,
    pub citation_text: String,
    pub doi: Option<String>,
    pub url: Option<String>,
    pub why_id: String,
    pub why_en: String,
    pub verified: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ResultBlock {
    Table(TableBlock),
    Chart(ChartBlock),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChartBlock {
    pub id: String,
    pub chart_kind: String,
    pub title: String,
    pub x_axis: ChartAxis,
    pub y_axis: ChartAxis,
    pub series: Vec<ChartSeries>,
    pub annotations: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChartAxis {
    pub label: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChartSeries {
    pub name: String,
    pub kind: String,
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub lo: Vec<f64>,
    pub hi: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TableBlock {
    pub id: String,
    pub title: String,
    pub columns: Vec<TableColumn>,
    pub rows: Vec<Vec<TableCell>>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableColumn {
    pub key: String,
    pub label: String,
    pub align: String,
    pub format: String,
    pub decimals: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TableCell {
    Number(Option<f64>),
    Integer(usize),
    Text(String),
}

/// Runs one catalogued method against an in-memory dataset. Registered methods
/// without engine dispatch return an explicit planned-method error.
pub fn run_method(dataset: &Dataset, request: &MethodRequest) -> Result<MethodResult, EngineError> {
    run_method_inner(dataset, request, None)
}

/// Runs a method while forwarding a cooperative cancellation flag into every
/// currently implemented long-running numerical path.
pub fn run_method_cancellable(
    dataset: &Dataset,
    request: &MethodRequest,
    cancelled: &AtomicBool,
) -> Result<MethodResult, EngineError> {
    run_method_inner(dataset, request, Some(cancelled))
}

fn run_method_inner(
    dataset: &Dataset,
    request: &MethodRequest,
    cancelled: Option<&AtomicBool>,
) -> Result<MethodResult, EngineError> {
    check_cancelled(cancelled)?;
    if dataset.dataset_id() != request.dataset_id {
        return Err(EngineError::InvalidRequest(format!(
            "request dataset id {} does not match loaded dataset {}",
            request.dataset_id,
            dataset.dataset_id()
        )));
    }
    let descriptor = method_descriptor(&request.method_id)
        .ok_or_else(|| EngineError::UnknownMethod(request.method_id.clone()))?;
    if descriptor.status == MethodStatus::Planned {
        return Err(EngineError::MethodNotImplemented(request.method_id.clone()));
    }
    if request.model.is_some() {
        if request.method_id.starts_with("sem.") {
            return Err(EngineError::MethodNotImplemented(request.method_id.clone()));
        }
        return Err(EngineError::InvalidRequest(
            "request.model is only valid for SEM methods".to_owned(),
        ));
    }
    if !descriptor.profiles_supported.contains(&request.profile) {
        return Err(EngineError::UnsupportedProfile {
            method_id: request.method_id.clone(),
            profile: request.profile.as_str().to_owned(),
        });
    }
    validate_method_request(&descriptor, request)?;

    let mut options_effective = BTreeMap::new();
    for option in &descriptor.options {
        check_cancelled(cancelled)?;
        let value = request
            .options
            .get(&option.key)
            .cloned()
            .unwrap_or_else(|| option.default.clone());
        options_effective.insert(option.key.clone(), value);
    }

    let (blocks, warnings) = match request.method_id.as_str() {
        DESCRIPTIVES_SUMMARY_ID => (run_summary(dataset, request, cancelled)?, Vec::new()),
        DESCRIPTIVES_EXPLORE_ID => (
            run_explore(dataset, request, &options_effective, cancelled)?,
            Vec::new(),
        ),
        DESCRIPTIVES_FREQUENCIES_ID => run_frequencies(dataset, request, cancelled)?,
        LILLIEFORS_ID => run_lilliefors(dataset, request, &options_effective, cancelled)?,
        ANDERSON_DARLING_ID => {
            run_anderson_darling(dataset, request, &options_effective, cancelled)?
        }
        BROWN_FORSYTHE_ID => {
            run_brown_forsythe(dataset, request, &options_effective, cancelled)?
        }
        MCNEMAR_ID => run_mcnemar(dataset, request, &options_effective, cancelled)?,
        COCHRAN_Q_ID => run_cochran_q(dataset, request, &options_effective, cancelled)?,
        MANTEL_HAENSZEL_ID => run_mantel_haenszel(dataset, request, &options_effective, cancelled)?,
        COHENS_KAPPA_ID => run_cohens_kappa(dataset, request, &options_effective, cancelled)?,
        CROSSTABS_ASSOCIATION_ID => run_crosstabs(dataset, request, cancelled)?,
        PEARSON_ID => run_pearson_correlation(dataset, request, &options_effective, cancelled)?,
        SPEARMAN_ID => run_spearman_correlation(dataset, request, &options_effective, cancelled)?,
        KENDALL_ID => run_kendall_correlation(dataset, request, &options_effective, cancelled)?,
        PARTIAL_CORR_ID => {
            run_partial_correlation(dataset, request, &options_effective, cancelled)?
        }
        CRONBACH_ALPHA_ID => run_cronbach_alpha(dataset, request, &options_effective, cancelled)?,
        MANN_WHITNEY_ID => run_mann_whitney(dataset, request, &options_effective, cancelled)?,
        WILCOXON_ID => run_wilcoxon_signed_rank(dataset, request, &options_effective, cancelled)?,
        SHAPIRO_WILK_ID => run_shapiro_wilk(dataset, request, &options_effective, cancelled)?,
        LEVENE_ID => run_levene(dataset, request, &options_effective, cancelled)?,
        BARTLETT_ID => run_bartlett(dataset, request, &options_effective, cancelled)?,
        TTEST_ONE_SAMPLE_ID => {
            run_one_sample_ttest(dataset, request, &options_effective, cancelled)?
        }
        TTEST_INDEPENDENT_ID => {
            run_independent_ttest(dataset, request, &options_effective, cancelled)?
        }
        TTEST_PAIRED_ID => run_paired_ttest(dataset, request, &options_effective, cancelled)?,
        ANOVA_ONEWAY_ID => run_oneway_anova(dataset, request, &options_effective, cancelled)?,
        ANOVA_TWOWAY_ID => run_twoway_anova(dataset, request, &options_effective, cancelled)?,
        OLS_ID => run_ols(dataset, request, &options_effective, cancelled)?,
        _ => return Err(EngineError::MethodNotImplemented(request.method_id.clone())),
    };
    check_cancelled(cancelled)?;

    Ok(MethodResult {
        contract: "1.0",
        method_id: request.method_id.clone(),
        profile: request.profile,
        seed: request.seed,
        engine_version: env!("CARGO_PKG_VERSION"),
        options_effective,
        warnings,
        blocks,
        references: descriptor
            .references
            .into_iter()
            .map(|reference| ResultReference {
                id: reference.id,
                citation_text: reference.citation_text,
                doi: reference.doi,
                url: reference.url,
                why_id: reference.why_id,
                why_en: reference.why_en,
                verified: reference.verified,
            })
            .collect(),
    })
}

fn validate_method_request(
    descriptor: &MethodDescriptor,
    request: &MethodRequest,
) -> Result<(), EngineError> {
    for role_name in request.roles.keys() {
        if !descriptor.slots.iter().any(|slot| &slot.key == role_name) {
            return Err(EngineError::InvalidRequest(format!(
                "unknown role slot {role_name} for {}",
                request.method_id
            )));
        }
    }
    for slot in &descriptor.slots {
        match request.roles.get(&slot.key) {
            Some(values) => {
                if slot.required && values.len() < slot.min {
                    return Err(EngineError::InvalidRequest(format!(
                        "role {} requires at least {} column(s)",
                        slot.key, slot.min
                    )));
                }
                if values.len() > slot.max {
                    return Err(EngineError::InvalidRequest(format!(
                        "role {} accepts at most {} column(s)",
                        slot.key, slot.max
                    )));
                }
            }
            None if slot.required => {
                return Err(EngineError::InvalidRequest(format!(
                    "required role {} is missing",
                    slot.key
                )));
            }
            None => {}
        }
    }
    for option_key in request.options.keys() {
        if !descriptor
            .options
            .iter()
            .any(|option| &option.key == option_key)
        {
            return Err(EngineError::InvalidRequest(format!(
                "unknown option {option_key} for {}",
                request.method_id
            )));
        }
    }
    for option in &descriptor.options {
        if let Some(value) = request.options.get(&option.key) {
            if !option_value_matches(option.kind, value) {
                return Err(EngineError::InvalidRequest(format!(
                    "option {} has the wrong value type",
                    option.key
                )));
            }
            if let MethodOptionValue::Number(number) = value {
                if !number.is_finite() {
                    return Err(EngineError::InvalidRequest(format!(
                        "option {} must be finite",
                        option.key
                    )));
                }
            }
            if request.method_id == DESCRIPTIVES_EXPLORE_ID && option.key == "histogram_bins" {
                match value {
                    MethodOptionValue::Integer(bins) if (1..=64).contains(bins) => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "histogram_bins must be an integer from 1 through 64".to_owned(),
                        ));
                    }
                }
            }
            if matches!(
                request.method_id.as_str(),
                SHAPIRO_WILK_ID
                    | LILLIEFORS_ID
                    | MCNEMAR_ID
                    | COCHRAN_Q_ID
                    | MANTEL_HAENSZEL_ID
                    | COHENS_KAPPA_ID
            ) && option.key == "na_action"
            {
                match value {
                    MethodOptionValue::String(action) if action == "fail" || action == "omit" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "na_action must be either fail or omit".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == COHENS_KAPPA_ID && option.key == "weighting" {
                match value {
                    MethodOptionValue::String(weighting)
                        if weighting == "none"
                            || weighting == "linear"
                            || weighting == "quadratic" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "weighting must be none, linear, or quadratic".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == LEVENE_ID && option.key == "center" {
                match value {
                    MethodOptionValue::String(center) if center == "median" || center == "mean" => {
                    }
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "center must be either median or mean".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == LEVENE_ID && option.key == "na_action" {
                match value {
                    MethodOptionValue::String(action) if action == "fail" || action == "omit" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "na_action must be either fail or omit".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == BARTLETT_ID && option.key == "na_action" {
                match value {
                    MethodOptionValue::String(action) if action == "fail" || action == "omit" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "na_action must be either fail or omit".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == TTEST_ONE_SAMPLE_ID && option.key == "alternative" {
                match value {
                    MethodOptionValue::String(alternative)
                        if alternative == "two.sided"
                            || alternative == "less"
                            || alternative == "greater" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "alternative must be two.sided, less, or greater".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == TTEST_ONE_SAMPLE_ID && option.key == "confidence" {
                match value {
                    MethodOptionValue::Number(confidence)
                        if *confidence > 0.0 && *confidence < 1.0 => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "confidence must be greater than zero and less than one".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == TTEST_ONE_SAMPLE_ID && option.key == "na_action" {
                match value {
                    MethodOptionValue::String(action) if action == "fail" || action == "omit" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "na_action must be either fail or omit".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == TTEST_INDEPENDENT_ID && option.key == "alternative" {
                match value {
                    MethodOptionValue::String(alternative)
                        if alternative == "two.sided"
                            || alternative == "less"
                            || alternative == "greater" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "alternative must be two.sided, less, or greater".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == TTEST_INDEPENDENT_ID && option.key == "confidence" {
                match value {
                    MethodOptionValue::Number(confidence)
                        if *confidence > 0.0 && *confidence < 1.0 => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "confidence must be greater than zero and less than one".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == TTEST_INDEPENDENT_ID && option.key == "na_action" {
                match value {
                    MethodOptionValue::String(action) if action == "fail" || action == "omit" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "na_action must be either fail or omit".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == TTEST_PAIRED_ID && option.key == "alternative" {
                match value {
                    MethodOptionValue::String(alternative)
                        if alternative == "two.sided"
                            || alternative == "less"
                            || alternative == "greater" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "alternative must be two.sided, less, or greater".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == TTEST_PAIRED_ID && option.key == "confidence" {
                match value {
                    MethodOptionValue::Number(confidence)
                        if *confidence > 0.0 && *confidence < 1.0 => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "confidence must be greater than zero and less than one".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == TTEST_PAIRED_ID && option.key == "na_action" {
                match value {
                    MethodOptionValue::String(action) if action == "fail" || action == "omit" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "na_action must be either fail or omit".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == PEARSON_ID && option.key == "alternative" {
                match value {
                    MethodOptionValue::String(alternative)
                        if alternative == "two.sided"
                            || alternative == "less"
                            || alternative == "greater" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "alternative must be two.sided, less, or greater".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == PEARSON_ID && option.key == "confidence" {
                match value {
                    MethodOptionValue::Number(confidence)
                        if *confidence > 0.0 && *confidence < 1.0 => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "confidence must be greater than zero and less than one".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == PEARSON_ID && option.key == "na_action" {
                match value {
                    MethodOptionValue::String(action) if action == "fail" || action == "omit" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "na_action must be either fail or omit".to_owned(),
                        ));
                    }
                }
            }
            if (request.method_id == SPEARMAN_ID
                || request.method_id == MANN_WHITNEY_ID
                || request.method_id == WILCOXON_ID)
                && option.key == "alternative"
            {
                match value {
                    MethodOptionValue::String(alternative)
                        if alternative == "two.sided"
                            || alternative == "less"
                            || alternative == "greater" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "alternative must be two.sided, less, or greater".to_owned(),
                        ));
                    }
                }
            }
            if (request.method_id == SPEARMAN_ID
                || request.method_id == MANN_WHITNEY_ID
                || request.method_id == WILCOXON_ID)
                && option.key == "exact"
            {
                match value {
                    MethodOptionValue::Boolean(false) => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "rank tests currently support only the asymptotic exact=false option"
                                .to_owned(),
                        ));
                    }
                }
            }
            if (request.method_id == SPEARMAN_ID
                || request.method_id == MANN_WHITNEY_ID
                || request.method_id == WILCOXON_ID)
                && option.key == "continuity"
            {
                match value {
                    MethodOptionValue::Boolean(false) => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "rank tests currently support continuity=false only".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == KENDALL_ID && option.key == "alternative" {
                match value {
                    MethodOptionValue::String(alternative)
                        if alternative == "two.sided"
                            || alternative == "less"
                            || alternative == "greater" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "alternative must be two.sided, less, or greater".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == KENDALL_ID && option.key == "exact" {
                match value {
                    MethodOptionValue::Boolean(false) => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "Kendall currently supports only the asymptotic exact=false option"
                                .to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == KENDALL_ID && option.key == "continuity" {
                match value {
                    MethodOptionValue::Boolean(false) => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "Kendall currently supports continuity=false only".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == CRONBACH_ALPHA_ID && option.key == "na_action" {
                match value {
                    MethodOptionValue::String(action) if action == "fail" || action == "omit" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "na_action must be either fail or omit".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == PARTIAL_CORR_ID && option.key == "method" {
                match value {
                    MethodOptionValue::String(method) if method == "pearson" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "partial correlation currently supports method=pearson only".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == PARTIAL_CORR_ID && option.key == "alternative" {
                match value {
                    MethodOptionValue::String(alternative)
                        if alternative == "two.sided"
                            || alternative == "less"
                            || alternative == "greater" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "alternative must be two.sided, less, or greater".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == PARTIAL_CORR_ID && option.key == "na_action" {
                match value {
                    MethodOptionValue::String(action) if action == "fail" || action == "omit" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "na_action must be either fail or omit".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == WILCOXON_ID && option.key == "na_action" {
                match value {
                    MethodOptionValue::String(action) if action == "fail" || action == "omit" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "na_action must be either fail or omit".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == MANN_WHITNEY_ID && option.key == "na_action" {
                match value {
                    MethodOptionValue::String(action) if action == "fail" || action == "omit" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "na_action must be either fail or omit".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == KENDALL_ID && option.key == "na_action" {
                match value {
                    MethodOptionValue::String(action) if action == "fail" || action == "omit" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "na_action must be either fail or omit".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == SPEARMAN_ID && option.key == "na_action" {
                match value {
                    MethodOptionValue::String(action) if action == "fail" || action == "omit" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "na_action must be either fail or omit".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == ANOVA_ONEWAY_ID && option.key == "na_action" {
                match value {
                    MethodOptionValue::String(action) if action == "fail" || action == "omit" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "na_action must be either fail or omit".to_owned(),
                        ));
                    }
                }
            }
            if request.method_id == ANOVA_TWOWAY_ID && option.key == "na_action" {
                match value {
                    MethodOptionValue::String(action) if action == "fail" || action == "omit" => {}
                    _ => {
                        return Err(EngineError::InvalidRequest(
                            "na_action must be either fail or omit".to_owned(),
                        ));
                    }
                }
            }
        }
    }
    Ok(())
}

fn option_value_matches(kind: MethodOptionKind, value: &MethodOptionValue) -> bool {
    matches!(
        (kind, value),
        (MethodOptionKind::Boolean, MethodOptionValue::Boolean(_))
            | (MethodOptionKind::Integer, MethodOptionValue::Integer(_))
            | (MethodOptionKind::Float, MethodOptionValue::Number(_))
            | (MethodOptionKind::String, MethodOptionValue::String(_))
    )
}

fn run_summary(
    dataset: &Dataset,
    request: &MethodRequest,
    cancelled: Option<&AtomicBool>,
) -> Result<Vec<ResultBlock>, EngineError> {
    let variables = request.roles.get("variables").ok_or_else(|| {
        EngineError::InvalidRequest("required role variables is missing".to_owned())
    })?;
    let frequency_weights = dataset_frequency_weights(dataset, cancelled)?;
    let mut rows = Vec::new();
    rows.try_reserve_exact(variables.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    for name in variables {
        check_cancelled(cancelled)?;
        let column = dataset
            .column(name)
            .ok_or_else(|| EngineError::ColumnNotFound(name.clone()))?;
        let summary = match frequency_weights.as_deref() {
            Some(weights) => summarize_column_frequency_weighted_inner(column, weights, cancelled)?,
            None => summarize_column_inner(column, cancelled)?,
        };
        rows.push(vec![
            TableCell::Text(name.clone()),
            TableCell::Integer(summary.n),
            TableCell::Integer(summary.missing),
            TableCell::Number(Some(summary.mean)),
            TableCell::Number(summary.sample_std_dev),
            TableCell::Number(summary.standard_error_mean),
            TableCell::Number(Some(summary.min)),
            TableCell::Number(Some(summary.q1)),
            TableCell::Number(Some(summary.median)),
            TableCell::Number(Some(summary.q3)),
            TableCell::Number(Some(summary.max)),
            TableCell::Number(Some(summary.iqr)),
            TableCell::Number(summary.skewness),
            TableCell::Number(summary.excess_kurtosis),
            TableCell::Number(summary.standard_error_skewness),
            TableCell::Number(summary.standard_error_excess_kurtosis),
            TableCell::Number(summary.mean_ci_95.map(|interval| interval.0)),
            TableCell::Number(summary.mean_ci_95.map(|interval| interval.1)),
        ]);
    }
    Ok(vec![ResultBlock::Table(TableBlock {
        id: "descriptives.summary".to_owned(),
        title: "Descriptive Statistics".to_owned(),
        columns: vec![
            table_column("variable", "Variable", "text", 0),
            table_column("n", "N", "int", 0),
            table_column("missing", "Missing", "int", 0),
            table_column("mean", "Mean", "num", 6),
            table_column("sample_std_dev", "Std. deviation", "num", 6),
            table_column("standard_error_mean", "Std. error mean", "num", 6),
            table_column("min", "Minimum", "num", 6),
            table_column("q1", "Q1", "num", 6),
            table_column("median", "Median", "num", 6),
            table_column("q3", "Q3", "num", 6),
            table_column("max", "Maximum", "num", 6),
            table_column("iqr", "IQR", "num", 6),
            table_column("skewness", "Skewness (adjusted)", "num", 6),
            table_column("excess_kurtosis", "Excess kurtosis (adjusted)", "num", 6),
            table_column(
                "standard_error_skewness",
                "SE skewness (normal theory)",
                "num",
                6,
            ),
            table_column(
                "standard_error_excess_kurtosis",
                "SE excess kurtosis (normal theory)",
                "num",
                6,
            ),
            table_column("mean_ci_95_lower", "Mean 95% CI lower", "num", 6),
            table_column("mean_ci_95_upper", "Mean 95% CI upper", "num", 6),
        ],
        rows,
        notes: {
            let mut notes = vec![
                "Standard deviation uses denominator n-1; quartiles use Hyndman-Fan type 7. Skewness is adjusted Fisher-Pearson G1; kurtosis is bias-corrected excess (normal = 0). Their standard errors are normal-theory null standard errors. Mean interval is two-sided 95% Student-t; shape moments are undefined for constant samples or insufficient n.".to_owned(),
            ];
            if frequency_weights.is_some() {
                notes.push("Frequency weights treat each positive integer weight as replicated cases; N is the contributing weight sum, sample variance uses N-1, and quartiles use Hyndman-Fan type 7 without expanding rows. Missing counts are raw excluded rows; zero weights are excluded but not missing.".to_owned());
            }
            notes
        },
    })])
}

const MAX_EXPLORE_CHART_POINTS: usize = 512;

fn run_explore(
    dataset: &Dataset,
    request: &MethodRequest,
    options_effective: &BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<Vec<ResultBlock>, EngineError> {
    let variables = request.roles.get("variables").ok_or_else(|| {
        EngineError::InvalidRequest("required role variables is missing".to_owned())
    })?;
    let mut blocks = run_summary(dataset, request, cancelled)?;
    if let Some(ResultBlock::Table(summary_table)) = blocks.first_mut() {
        summary_table.id = "descriptives.explore".to_owned();
        summary_table.title = "Exploratory Descriptive Statistics".to_owned();
        for column in &mut summary_table.columns {
            column.key = match column.key.as_str() {
                "excess_kurtosis" => "kurtosis".to_owned(),
                "standard_error_skewness" => "skewness_standard_error".to_owned(),
                "standard_error_excess_kurtosis" => "kurtosis_standard_error".to_owned(),
                "mean_ci_95_lower" => "mean_ci95_low".to_owned(),
                "mean_ci_95_upper" => "mean_ci95_high".to_owned(),
                key => key.to_owned(),
            };
        }
        summary_table.notes.push(
            "Distribution graphics accompany this table: equal-width histogram and normal Q-Q plot for each selected variable."
                .to_owned(),
        );
    }
    let frequency_weights = dataset_frequency_weights(dataset, cancelled)?;
    let bins = match options_effective.get("histogram_bins") {
        Some(MethodOptionValue::Integer(bins)) => usize::try_from(*bins)
            .map_err(|_| EngineError::InvalidRequest("invalid histogram_bins".to_owned()))?,
        _ => {
            return Err(EngineError::InvalidRequest(
                "invalid histogram_bins".to_owned(),
            ));
        }
    };
    blocks
        .try_reserve_exact(variables.len().saturating_mul(2))
        .map_err(|_| EngineError::AllocationFailed)?;

    for (index, name) in variables.iter().enumerate() {
        check_cancelled(cancelled)?;
        let column = dataset
            .column(name)
            .ok_or_else(|| EngineError::ColumnNotFound(name.clone()))?;
        let mut values = Vec::new();
        values
            .try_reserve_exact(column.data().len())
            .map_err(|_| EngineError::AllocationFailed)?;
        let mut effective_n = 0_u64;
        for row in 0..column.data().len() {
            if row & 1023 == 0 {
                check_cancelled(cancelled)?;
            }
            let weight = match frequency_weights.as_deref() {
                Some(weights) => {
                    let Some(weight) = weights[row] else {
                        continue;
                    };
                    weight
                }
                None => 1,
            };
            if weight == 0 {
                continue;
            }
            let Some(value) = numeric_value_at(column, row)? else {
                continue;
            };
            effective_n = effective_n
                .checked_add(weight)
                .filter(|total| *total <= MAX_FREQUENCY_WEIGHT_TOTAL)
                .ok_or_else(|| {
                    EngineError::InvalidRequest("frequency-weight total exceeds 2^53".to_owned())
                })?;
            values.push((value, weight));
        }
        if effective_n == 0 {
            return Err(EngineError::EmptySample);
        }
        sort_frequency_values_cancellable(&mut values, cancelled)?;
        let minimum = values[0].0;
        let maximum = values[values.len() - 1].0;
        let q1 = frequency_quantile_type7(&values, effective_n, 0.25)
            .ok_or_else(|| EngineError::InvalidRequest("invalid histogram quartile".to_owned()))?;
        let median = frequency_quantile_type7(&values, effective_n, 0.5)
            .ok_or_else(|| EngineError::InvalidRequest("invalid exploratory median".to_owned()))?;
        let q3 = frequency_quantile_type7(&values, effective_n, 0.75)
            .ok_or_else(|| EngineError::InvalidRequest("invalid histogram quartile".to_owned()))?;
        let range = maximum - minimum;
        if !range.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index });
        }
        let sample = ExploreVariable {
            name,
            index,
            values: &values,
            effective_n,
            minimum,
            maximum,
            q1,
            median,
            q3,
        };
        let histogram = build_histogram_chart(&sample, bins, cancelled)?;
        let qq = build_normal_qq_chart(&sample, cancelled)?;
        blocks.push(ResultBlock::Chart(histogram));
        blocks.push(ResultBlock::Chart(qq));
    }
    check_cancelled(cancelled)?;
    Ok(blocks)
}

struct ExploreVariable<'a> {
    name: &'a str,
    index: usize,
    values: &'a [(f64, u64)],
    effective_n: u64,
    minimum: f64,
    maximum: f64,
    q1: f64,
    median: f64,
    q3: f64,
}

fn build_histogram_chart(
    sample: &ExploreVariable<'_>,
    bins: usize,
    cancelled: Option<&AtomicBool>,
) -> Result<ChartBlock, EngineError> {
    let mut counts = Vec::new();
    counts
        .try_reserve_exact(bins)
        .map_err(|_| EngineError::AllocationFailed)?;
    counts.resize(bins, 0.0);
    let range = sample.maximum - sample.minimum;
    for (row, (value, weight)) in sample.values.iter().enumerate() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let bin = if range == 0.0 {
            0
        } else if *value == sample.maximum {
            bins - 1
        } else {
            (((*value - sample.minimum) / range * bins as f64).floor() as usize).min(bins - 1)
        };
        counts[bin] += *weight as f64;
        if !counts[bin].is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index: row });
        }
    }

    let mut centers = Vec::new();
    centers
        .try_reserve_exact(bins)
        .map_err(|_| EngineError::AllocationFailed)?;
    for bin in 0..bins {
        let center = if range == 0.0 {
            sample.minimum
        } else {
            sample.minimum + range * ((bin as f64 + 0.5) / bins as f64)
        };
        if !center.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index: bin });
        }
        centers.push(center);
    }

    Ok(ChartBlock {
        id: format!("descriptives.explore.histogram.{}", sample.index),
        chart_kind: "generic".to_owned(),
        title: format!("Histogram — {}", sample.name),
        x_axis: ChartAxis {
            label: sample.name.to_owned(),
        },
        y_axis: ChartAxis {
            label: "Frequency".to_owned(),
        },
        series: vec![ChartSeries {
            name: sample.name.to_owned(),
            kind: "bars".to_owned(),
            x: centers,
            y: counts,
            lo: Vec::new(),
            hi: Vec::new(),
        }],
        annotations: vec![format!(
            "Equal-width histogram with {bins} bins; final bin includes the maximum. Frequency uses effective replicated-case N={}.",
            sample.effective_n
        )],
    })
}

fn build_normal_qq_chart(
    sample: &ExploreVariable<'_>,
    cancelled: Option<&AtomicBool>,
) -> Result<ChartBlock, EngineError> {
    let point_count = usize::try_from(sample.effective_n.min(MAX_EXPLORE_CHART_POINTS as u64))
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut theoretical = Vec::new();
    theoretical
        .try_reserve_exact(point_count)
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut observed = Vec::new();
    observed
        .try_reserve_exact(point_count)
        .map_err(|_| EngineError::AllocationFailed)?;
    for point in 0..point_count {
        if point & 127 == 0 {
            check_cancelled(cancelled)?;
        }
        let rank = if point_count == 1 {
            0
        } else {
            ((point as f64 * (sample.effective_n - 1) as f64) / (point_count - 1) as f64).round()
                as u64
        };
        let probability = ((rank as f64 + 0.5) / sample.effective_n as f64)
            .clamp(f64::EPSILON, 1.0 - f64::EPSILON);
        let expected = inverse_standard_normal(probability);
        let actual = frequency_order_statistic(sample.values, rank)
            .ok_or_else(|| EngineError::InvalidRequest("invalid Q-Q order statistic".to_owned()))?;
        if !expected.is_finite() || !actual.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index: point });
        }
        theoretical.push(expected);
        observed.push(actual);
    }

    let slope = (sample.q3 - sample.q1) / 1.348_979_500_392_163_4;
    if !slope.is_finite() {
        return Err(EngineError::NonFiniteIntermediate {
            index: sample.index,
        });
    }
    let line_start = theoretical.first().copied().unwrap_or(0.0);
    let line_end = theoretical.last().copied().unwrap_or(0.0);
    let line_y = [
        sample.median + slope * line_start,
        sample.median + slope * line_end,
    ];
    if line_y.iter().any(|value| !value.is_finite()) {
        return Err(EngineError::NonFiniteIntermediate {
            index: sample.index,
        });
    }

    Ok(ChartBlock {
        id: format!("descriptives.qq.{}", sample.index),
        chart_kind: "qq".to_owned(),
        title: format!("Normal Q-Q plot — {}", sample.name),
        x_axis: ChartAxis {
            label: "Theoretical standard-normal quantile".to_owned(),
        },
        y_axis: ChartAxis {
            label: format!("Observed quantile — {}", sample.name),
        },
        series: vec![
            ChartSeries {
                name: "Observed quantiles".to_owned(),
                kind: "points".to_owned(),
                x: theoretical.clone(),
                y: observed,
                lo: Vec::new(),
                hi: Vec::new(),
            },
            ChartSeries {
                name: "Quartile reference line".to_owned(),
                kind: "line".to_owned(),
                x: vec![line_start, line_end],
                y: line_y.to_vec(),
                lo: Vec::new(),
                hi: Vec::new(),
            },
        ],
        annotations: vec![format!(
            "Deterministic normal Q-Q points; at most {MAX_EXPLORE_CHART_POINTS} plotted. Plotting positions are (rank+0.5)/N; line passes through the observed median and quartiles."
        )],
    })
}

fn inverse_standard_normal(probability: f64) -> f64 {
    const A: [f64; 6] = [
        -3.969_683_028_665_376e1,
        2.209_460_984_245_205e2,
        -2.759_285_104_469_687e2,
        1.383_577_518_672_69e2,
        -3.066_479_806_614_716e1,
        2.506_628_277_459_239,
    ];
    const B: [f64; 5] = [
        -5.447_609_879_822_406e1,
        1.615_858_368_580_409e2,
        -1.556_989_798_598_866e2,
        6.680_131_188_771_972e1,
        -1.328_068_155_288_572e1,
    ];
    const C: [f64; 6] = [
        -7.784_894_002_430_293e-3,
        -3.223_964_580_411_365e-1,
        -2.400_758_277_161_838,
        -2.549_732_539_343_734,
        4.374_664_141_464_968,
        2.938_163_982_698_783,
    ];
    const D: [f64; 4] = [
        7.784_695_709_041_462e-3,
        3.224_671_290_700_398e-1,
        2.445_134_137_142_996,
        3.754_408_661_907_416,
    ];
    const LOWER: f64 = 0.024_25;
    const UPPER: f64 = 1.0 - LOWER;

    if probability < LOWER {
        let q = (-2.0 * probability.ln()).sqrt();
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    } else if probability <= UPPER {
        let q = probability - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    } else {
        let q = (-2.0 * (1.0 - probability).ln()).sqrt();
        -(((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    }
}

fn inverse_standard_normal_refined(probability: f64) -> Result<f64, EngineError> {
    if !probability.is_finite() || probability <= 0.0 || probability >= 1.0 {
        return Err(EngineError::InvalidRequest(
            "normal quantile probability must be strictly between zero and one".to_owned(),
        ));
    }
    let tail_probability = probability.min(1.0 - probability);
    let mut magnitude = inverse_standard_normal(1.0 - tail_probability);
    for _ in 0..2 {
        let tail = standard_normal_survival(magnitude)?;
        let density = (-0.5 * magnitude.powi(2)).exp() / (2.0 * std::f64::consts::PI).sqrt();
        if !density.is_finite() || density <= 0.0 {
            return Err(EngineError::NonFiniteIntermediate { index: 0 });
        }
        magnitude += (tail - tail_probability) / density;
    }
    let quantile = if probability < 0.5 {
        -magnitude
    } else {
        magnitude
    };
    if quantile.is_finite() {
        Ok(quantile)
    } else {
        Err(EngineError::NonFiniteIntermediate { index: 0 })
    }
}

fn run_pearson_correlation(
    dataset: &Dataset,
    request: &MethodRequest,
    options_effective: &BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    let variables = request.roles.get("variables").ok_or_else(|| {
        EngineError::InvalidRequest("required role variables is missing".to_owned())
    })?;
    if variables.len() != 2 || variables[0] == variables[1] {
        return Err(EngineError::InvalidRequest(
            "Pearson correlation requires two different numeric variables".to_owned(),
        ));
    }
    let first = dataset
        .column(&variables[0])
        .ok_or_else(|| EngineError::ColumnNotFound(variables[0].clone()))?;
    let second = dataset
        .column(&variables[1])
        .ok_or_else(|| EngineError::ColumnNotFound(variables[1].clone()))?;
    if first.data().len() != second.data().len() {
        return Err(EngineError::InvalidRequest(
            "Pearson variables must have the same number of rows".to_owned(),
        ));
    }
    let alternative = match options_effective.get("alternative") {
        Some(MethodOptionValue::String(value))
            if value == "two.sided" || value == "less" || value == "greater" =>
        {
            value.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "alternative must be two.sided, less, or greater".to_owned(),
            ));
        }
    };
    let confidence = match options_effective.get("confidence") {
        Some(MethodOptionValue::Number(value))
            if value.is_finite() && *value > 0.0 && *value < 1.0 =>
        {
            *value
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "confidence must be greater than zero and less than one".to_owned(),
            ));
        }
    };
    let na_action = match options_effective.get("na_action") {
        Some(MethodOptionValue::String(value)) if value == "fail" || value == "omit" => {
            value.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "na_action must be either fail or omit".to_owned(),
            ));
        }
    };
    let frequency_weights = dataset_frequency_weights(dataset, cancelled)?;
    let mut count = 0_u64;
    let mut mean_x = 0.0;
    let mut mean_y = 0.0;
    let mut sum_xx = 0.0;
    let mut sum_yy = 0.0;
    let mut sum_xy = 0.0;
    let mut missing_rows = 0_usize;
    for row in 0..first.data().len() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let weight = match frequency_weights.as_deref() {
            Some(weights) => match weights[row] {
                Some(weight) => weight,
                None => {
                    missing_rows = missing_rows.saturating_add(1);
                    continue;
                }
            },
            None => 1,
        };
        if weight == 0 {
            continue;
        }
        let (Some(x), Some(y)) = (
            numeric_value_at(first, row)?,
            numeric_value_at(second, row)?,
        ) else {
            missing_rows = missing_rows.saturating_add(1);
            continue;
        };
        let next_count = count
            .checked_add(weight)
            .filter(|n| *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
            .ok_or_else(|| {
                EngineError::InvalidRequest(
                    "effective Pearson sample size exceeds supported count".to_owned(),
                )
            })?;
        let weight_f = weight as f64;
        let next_count_f = next_count as f64;
        let delta_x = x - mean_x;
        let delta_y = y - mean_y;
        let next_mean_x = mean_x + delta_x * weight_f / next_count_f;
        let next_mean_y = mean_y + delta_y * weight_f / next_count_f;
        sum_xx += weight_f * delta_x * (x - next_mean_x);
        sum_yy += weight_f * delta_y * (y - next_mean_y);
        sum_xy += weight_f * delta_x * (y - next_mean_y);
        mean_x = next_mean_x;
        mean_y = next_mean_y;
        count = next_count;
    }
    if na_action == "fail" && missing_rows > 0 {
        return Err(EngineError::InvalidRequest(format!(
            "Pearson variables {} and {} have {missing_rows} incomplete cases; use na_action=omit to exclude them",
            variables[0], variables[1]
        )));
    }
    if count < 3 {
        return Err(EngineError::InvalidRequest(format!(
            "Pearson correlation test requires at least 3 complete observations; found {count}"
        )));
    }
    if !sum_xx.is_finite() || !sum_yy.is_finite() || !sum_xy.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    if sum_xx <= 0.0 || sum_yy <= 0.0 {
        return Err(EngineError::InvalidRequest(
            "Pearson correlation is undefined when either variable is constant or numerically degenerate"
                .to_owned(),
        ));
    }
    let denominator = sum_xx.sqrt() * sum_yy.sqrt();
    if !denominator.is_finite() || denominator <= 0.0 {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let correlation = (sum_xy / denominator).clamp(-1.0, 1.0);
    let degrees_freedom = count - 2;
    let df = usize::try_from(degrees_freedom).map_err(|_| {
        EngineError::InvalidRequest(
            "Pearson degrees of freedom exceed the result-table range".to_owned(),
        )
    })?;
    let n = usize::try_from(count).map_err(|_| {
        EngineError::InvalidRequest(
            "Pearson sample size exceeds the result-table integer range".to_owned(),
        )
    })?;
    let (statistic, p_value) = if correlation.abs() == 1.0 {
        let p = match alternative {
            "two.sided" => 0.0,
            "greater" if correlation > 0.0 => 0.0,
            "less" if correlation < 0.0 => 0.0,
            _ => 1.0,
        };
        (None, p)
    } else {
        let statistic = correlation * (degrees_freedom as f64 / (1.0 - correlation.powi(2))).sqrt();
        let cdf = student_t_cdf(statistic, degrees_freedom as f64);
        let p = match alternative {
            "two.sided" => 2.0 * cdf.min(1.0 - cdf),
            "less" => cdf,
            "greater" => 1.0 - cdf,
            _ => unreachable!("alternative is validated"),
        }
        .clamp(0.0, 1.0);
        (Some(statistic), p)
    };
    let (ci_lower, ci_upper) = if count > 3 {
        if correlation.abs() == 1.0 {
            (Some(correlation), Some(correlation))
        } else {
            let z = correlation.atanh();
            let critical = inverse_standard_normal_refined(0.5 + confidence * 0.5)?;
            let margin = critical / (count as f64 - 3.0).sqrt();
            (Some((z - margin).tanh()), Some((z + margin).tanh()))
        }
    } else {
        (None, None)
    };
    if !correlation.is_finite()
        || !p_value.is_finite()
        || ci_lower.is_some_and(|value| !value.is_finite())
        || ci_upper.is_some_and(|value| !value.is_finite())
        || statistic.is_some_and(|value| !value.is_finite())
    {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let warnings = if missing_rows > 0 {
        vec![ResultWarning {
            code: "W_LISTWISE_DELETION".to_owned(),
            message_id: format!("{missing_rows} baris tidak lengkap dikeluarkan dari korelasi."),
            message_en: format!(
                "{missing_rows} incomplete rows were omitted from the correlation."
            ),
        }]
    } else {
        Vec::new()
    };
    Ok((
        vec![ResultBlock::Table(TableBlock {
            id: "correlation.pearson".to_owned(),
            title: "Pearson Correlation".to_owned(),
            columns: vec![
                table_column("correlation", "Pearson r", "num", 8),
                table_column("statistic", "t", "num", 8),
                table_column("df", "df", "int", 0),
                table_column("p_value", "p-value", "p", 8),
                table_column(
                    "ci_lower",
                    &format!("{:.0}% CI lower", confidence * 100.0),
                    "num",
                    8,
                ),
                table_column(
                    "ci_upper",
                    &format!("{:.0}% CI upper", confidence * 100.0),
                    "num",
                    8,
                ),
                table_column("n", "N", "int", 0),
            ],
            rows: vec![vec![
                TableCell::Number(Some(correlation)),
                TableCell::Number(statistic),
                TableCell::Integer(df),
                TableCell::Number(Some(p_value)),
                TableCell::Number(ci_lower),
                TableCell::Number(ci_upper),
                TableCell::Integer(n),
            ]],
            notes: vec![
                "Pearson product-moment correlation; the zero-correlation test uses a t distribution and confidence limits use Fisher's z transform."
                    .to_owned(),
                format!("Alternative: {alternative}; confidence level: {confidence:.3}."),
            ],
        })],
        warnings,
    ))
}

fn weighted_midranks(
    values: &[f64],
    weights: &[u64],
    cancelled: Option<&AtomicBool>,
) -> Result<Vec<f64>, EngineError> {
    if values.len() != weights.len() {
        return Err(EngineError::InvalidRequest(
            "rank values and weights must have the same length".to_owned(),
        ));
    }
    let mut order = Vec::new();
    order
        .try_reserve_exact(values.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    order.extend(0..values.len());
    check_cancelled(cancelled)?;
    order.sort_by(|left, right| values[*left].total_cmp(&values[*right]));
    check_cancelled(cancelled)?;
    let mut ranks = Vec::new();
    ranks
        .try_reserve_exact(values.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    ranks.resize(values.len(), 0.0);
    let mut cumulative = 0_u64;
    let mut start = 0_usize;
    while start < order.len() {
        check_cancelled(cancelled)?;
        let value = values[order[start]];
        let mut end = start + 1;
        let mut tied_weight = weights[order[start]];
        while end < order.len() && values[order[end]] == value {
            tied_weight = tied_weight
                .checked_add(weights[order[end]])
                .ok_or_else(|| EngineError::InvalidRequest("rank frequency overflow".to_owned()))?;
            end += 1;
        }
        let rank = cumulative as f64 + (tied_weight as f64 + 1.0) * 0.5;
        for index in start..end {
            ranks[order[index]] = rank;
        }
        cumulative = cumulative
            .checked_add(tied_weight)
            .ok_or_else(|| EngineError::InvalidRequest("rank frequency overflow".to_owned()))?;
        start = end;
    }
    Ok(ranks)
}

fn run_mann_whitney(
    dataset: &Dataset,
    request: &MethodRequest,
    options_effective: &BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    let group_a_name = request
        .roles
        .get("group_a")
        .and_then(|values| values.first())
        .ok_or_else(|| EngineError::InvalidRequest("group_a role is missing".to_owned()))?;
    let group_b_name = request
        .roles
        .get("group_b")
        .and_then(|values| values.first())
        .ok_or_else(|| EngineError::InvalidRequest("group_b role is missing".to_owned()))?;
    if group_a_name == group_b_name {
        return Err(EngineError::InvalidRequest(
            "group_a and group_b must refer to different columns".to_owned(),
        ));
    }
    let group_a_column = dataset
        .column(group_a_name)
        .ok_or_else(|| EngineError::ColumnNotFound(group_a_name.clone()))?;
    let group_b_column = dataset
        .column(group_b_name)
        .ok_or_else(|| EngineError::ColumnNotFound(group_b_name.clone()))?;
    let alternative = match options_effective.get("alternative") {
        Some(MethodOptionValue::String(value))
            if value == "two.sided" || value == "less" || value == "greater" =>
        {
            value.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "alternative must be two.sided, less, or greater".to_owned(),
            ));
        }
    };
    if !matches!(
        options_effective.get("exact"),
        Some(MethodOptionValue::Boolean(false))
    ) {
        return Err(EngineError::InvalidRequest(
            "Mann–Whitney currently supports only the asymptotic exact=false option".to_owned(),
        ));
    }
    if !matches!(
        options_effective.get("continuity"),
        Some(MethodOptionValue::Boolean(false))
    ) {
        return Err(EngineError::InvalidRequest(
            "Mann–Whitney currently supports continuity=false only".to_owned(),
        ));
    }
    let na_action = match options_effective.get("na_action") {
        Some(MethodOptionValue::String(value)) if value == "fail" || value == "omit" => {
            value.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "na_action must be either fail or omit".to_owned(),
            ));
        }
    };
    let frequency_weights = dataset_frequency_weights(dataset, cancelled)?;
    let (observations_a, missing_a) =
        collect_ttest_sample(group_a_column, frequency_weights.as_deref(), cancelled)?;
    let (observations_b, missing_b) =
        collect_ttest_sample(group_b_column, frequency_weights.as_deref(), cancelled)?;
    if na_action == "fail" && (missing_a > 0 || missing_b > 0) {
        return Err(EngineError::InvalidRequest(format!(
            "group_a {group_a_name} has {missing_a} missing cases and group_b {group_b_name} has {missing_b}; use na_action=omit to exclude missing values"
        )));
    }
    let n_a = observations_a
        .iter()
        .try_fold(0_u64, |total, (_, weight)| total.checked_add(*weight))
        .filter(|n| *n > 0 && *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
        .ok_or_else(|| {
            EngineError::InvalidRequest(
                "Mann–Whitney group_a must have positive effective size".to_owned(),
            )
        })?;
    let n_b = observations_b
        .iter()
        .try_fold(0_u64, |total, (_, weight)| total.checked_add(*weight))
        .filter(|n| *n > 0 && *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
        .ok_or_else(|| {
            EngineError::InvalidRequest(
                "Mann–Whitney group_b must have positive effective size".to_owned(),
            )
        })?;
    let n = n_a
        .checked_add(n_b)
        .filter(|n| *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
        .ok_or_else(|| {
            EngineError::InvalidRequest(
                "effective Mann–Whitney sample size exceeds supported count".to_owned(),
            )
        })?;

    let mut pooled_values = Vec::new();
    let mut pooled_weights = Vec::new();
    let pooled_len = observations_a
        .len()
        .checked_add(observations_b.len())
        .ok_or(EngineError::AllocationFailed)?;
    pooled_values
        .try_reserve_exact(pooled_len)
        .map_err(|_| EngineError::AllocationFailed)?;
    pooled_weights
        .try_reserve_exact(pooled_len)
        .map_err(|_| EngineError::AllocationFailed)?;
    pooled_values.extend(observations_a.iter().map(|(value, _)| *value));
    pooled_values.extend(observations_b.iter().map(|(value, _)| *value));
    pooled_weights.extend(observations_a.iter().map(|(_, weight)| *weight));
    pooled_weights.extend(observations_b.iter().map(|(_, weight)| *weight));
    let ranks = weighted_midranks(&pooled_values, &pooled_weights, cancelled)?;
    let rank_sum_a = observations_a
        .iter()
        .enumerate()
        .map(|(index, (_, weight))| ranks[index] * *weight as f64)
        .sum::<f64>();
    let mut ordered = Vec::new();
    ordered
        .try_reserve_exact(pooled_len)
        .map_err(|_| EngineError::AllocationFailed)?;
    ordered.extend(
        pooled_values
            .iter()
            .copied()
            .zip(pooled_weights.iter().copied()),
    );
    sort_frequency_values_cancellable(&mut ordered, cancelled)?;
    let mut tie_correction = 0.0;
    let mut start = 0;
    while start < ordered.len() {
        check_cancelled(cancelled)?;
        let mut end = start + 1;
        let mut tied_weight = ordered[start].1;
        while end < ordered.len() && ordered[end].0 == ordered[start].0 {
            tied_weight = tied_weight.checked_add(ordered[end].1).ok_or_else(|| {
                EngineError::InvalidRequest("Mann–Whitney tie frequency overflow".to_owned())
            })?;
            end += 1;
        }
        let tied = tied_weight as f64;
        tie_correction += tied * tied * tied - tied;
        start = end;
    }
    let n_f = n as f64;
    let variance =
        n_a as f64 * n_b as f64 / 12.0 * ((n_f + 1.0) - tie_correction / (n_f * (n_f - 1.0)));
    if !rank_sum_a.is_finite() || !variance.is_finite() || variance <= 0.0 {
        return Err(EngineError::InvalidRequest(
            "Mann–Whitney normal approximation is undefined for these samples".to_owned(),
        ));
    }
    let statistic = rank_sum_a - n_a as f64 * (n_a as f64 + 1.0) * 0.5;
    let z = (statistic - n_a as f64 * n_b as f64 * 0.5) / variance.sqrt();
    let p_value = match alternative {
        "two.sided" => (2.0 * standard_normal_survival(z.abs())?).clamp(0.0, 1.0),
        "less" => standard_normal_survival(-z)?,
        "greater" => standard_normal_survival(z)?,
        _ => unreachable!(),
    };
    if !z.is_finite() || !p_value.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let n_a = usize::try_from(n_a).map_err(|_| {
        EngineError::InvalidRequest("Mann–Whitney group size exceeds result-table range".to_owned())
    })?;
    let n_b = usize::try_from(n_b).map_err(|_| {
        EngineError::InvalidRequest("Mann–Whitney group size exceeds result-table range".to_owned())
    })?;
    let missing_total = missing_a.saturating_add(missing_b);
    let warnings = if missing_total > 0 {
        vec![ResultWarning {
            code: "W_LISTWISE_DELETION".to_owned(),
            message_id: format!("{missing_total} nilai hilang dikeluarkan dari uji Mann–Whitney."),
            message_en: format!(
                "{missing_total} missing values were omitted from the Mann–Whitney test."
            ),
        }]
    } else {
        Vec::new()
    };
    Ok((
        vec![ResultBlock::Table(TableBlock {
            id: "nonpar.mann_whitney".to_owned(),
            title: "Mann–Whitney Rank Sum Test".to_owned(),
            columns: vec![
                table_column("statistic", "W", "num", 8),
                table_column("p_value", "p-value", "p", 8),
                table_column("n_a", "N A", "int", 0),
                table_column("n_b", "N B", "int", 0),
            ],
            rows: vec![vec![
                TableCell::Number(Some(statistic)),
                TableCell::Number(Some(p_value)),
                TableCell::Integer(n_a),
                TableCell::Integer(n_b),
            ]],
            notes: vec![
                "W is the group A rank sum minus n_A(n_A+1)/2. Inference uses the asymptotic normal approximation with tie correction (exact=false, continuity=false).".to_owned(),
                format!("Alternative: {alternative}."),
            ],
        })],
        warnings,
    ))
}

fn run_wilcoxon_signed_rank(
    dataset: &Dataset,
    request: &MethodRequest,
    options_effective: &BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    let first_name = request
        .roles
        .get("first")
        .and_then(|values| values.first())
        .ok_or_else(|| EngineError::InvalidRequest("first role is missing".to_owned()))?;
    let second_name = request
        .roles
        .get("second")
        .and_then(|values| values.first())
        .ok_or_else(|| EngineError::InvalidRequest("second role is missing".to_owned()))?;
    if first_name == second_name {
        return Err(EngineError::InvalidRequest(
            "first and second must refer to different columns".to_owned(),
        ));
    }
    let first = dataset
        .column(first_name)
        .ok_or_else(|| EngineError::ColumnNotFound(first_name.clone()))?;
    let second = dataset
        .column(second_name)
        .ok_or_else(|| EngineError::ColumnNotFound(second_name.clone()))?;
    if first.data().len() != second.data().len() {
        return Err(EngineError::InvalidRequest(
            "Wilcoxon paired variables must have the same number of rows".to_owned(),
        ));
    }
    let alternative = match options_effective.get("alternative") {
        Some(MethodOptionValue::String(value))
            if value == "two.sided" || value == "less" || value == "greater" =>
        {
            value.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "alternative must be two.sided, less, or greater".to_owned(),
            ));
        }
    };
    if !matches!(
        options_effective.get("exact"),
        Some(MethodOptionValue::Boolean(false))
    ) {
        return Err(EngineError::InvalidRequest(
            "Wilcoxon signed-rank currently supports only asymptotic exact=false".to_owned(),
        ));
    }
    if !matches!(
        options_effective.get("continuity"),
        Some(MethodOptionValue::Boolean(false))
    ) {
        return Err(EngineError::InvalidRequest(
            "Wilcoxon signed-rank currently supports continuity=false only".to_owned(),
        ));
    }
    let na_action = match options_effective.get("na_action") {
        Some(MethodOptionValue::String(value)) if value == "fail" || value == "omit" => {
            value.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "na_action must be either fail or omit".to_owned(),
            ));
        }
    };
    let frequency_weights = dataset_frequency_weights(dataset, cancelled)?;
    let row_count = first.data().len();
    let mut signed_differences = Vec::new();
    let mut weights = Vec::new();
    signed_differences
        .try_reserve_exact(row_count)
        .map_err(|_| EngineError::AllocationFailed)?;
    weights
        .try_reserve_exact(row_count)
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut missing_pairs = 0_usize;
    let mut zero_weight = 0_u64;
    for row in 0..row_count {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let weight = match frequency_weights.as_deref() {
            Some(row_weights) => match row_weights[row] {
                Some(weight) => weight,
                None => {
                    missing_pairs = missing_pairs.saturating_add(1);
                    continue;
                }
            },
            None => 1,
        };
        if weight == 0 {
            continue;
        }
        let (Some(first_value), Some(second_value)) = (
            numeric_value_at(first, row)?,
            numeric_value_at(second, row)?,
        ) else {
            missing_pairs = missing_pairs.saturating_add(1);
            continue;
        };
        let difference = first_value - second_value;
        if !difference.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index: row });
        }
        if difference == 0.0 {
            zero_weight = zero_weight.checked_add(weight).ok_or_else(|| {
                EngineError::InvalidRequest(
                    "Wilcoxon zero-difference frequency overflow".to_owned(),
                )
            })?;
            continue;
        }
        signed_differences.push(difference);
        weights.push(weight);
    }
    if na_action == "fail" && missing_pairs > 0 {
        return Err(EngineError::InvalidRequest(format!(
            "paired variables have {missing_pairs} incomplete cases; use na_action=omit to exclude them"
        )));
    }
    let n = weights
        .iter()
        .try_fold(0_u64, |total, weight| total.checked_add(*weight))
        .filter(|n| *n > 0 && *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
        .ok_or_else(|| {
            EngineError::InvalidRequest(
                "Wilcoxon signed-rank requires positive effective nonzero differences".to_owned(),
            )
        })?;
    let absolute_differences = signed_differences
        .iter()
        .map(|difference| difference.abs())
        .collect::<Vec<_>>();
    let ranks = weighted_midranks(&absolute_differences, &weights, cancelled)?;
    let mut positive_rank_sum = 0.0;
    for (index, rank) in ranks.iter().enumerate() {
        if signed_differences[index] > 0.0 {
            positive_rank_sum += rank * weights[index] as f64;
        }
    }
    let mut ordered = Vec::new();
    ordered
        .try_reserve_exact(absolute_differences.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    ordered.extend(
        absolute_differences
            .iter()
            .copied()
            .zip(weights.iter().copied()),
    );
    sort_frequency_values_cancellable(&mut ordered, cancelled)?;
    let mut tie_correction = 0.0;
    let mut start = 0;
    while start < ordered.len() {
        check_cancelled(cancelled)?;
        let mut end = start + 1;
        let mut tied_weight = ordered[start].1;
        while end < ordered.len() && ordered[end].0 == ordered[start].0 {
            tied_weight = tied_weight.checked_add(ordered[end].1).ok_or_else(|| {
                EngineError::InvalidRequest("Wilcoxon tie frequency overflow".to_owned())
            })?;
            end += 1;
        }
        let tied = tied_weight as f64;
        tie_correction += tied * tied * tied - tied;
        start = end;
    }
    let n_f = n as f64;
    let variance = n_f * (n_f + 1.0) * (2.0 * n_f + 1.0) / 24.0 - tie_correction / 48.0;
    if !variance.is_finite() || variance <= 0.0 || !positive_rank_sum.is_finite() {
        return Err(EngineError::InvalidRequest(
            "Wilcoxon signed-rank normal approximation is undefined for these pairs".to_owned(),
        ));
    }
    let statistic = positive_rank_sum;
    let z = (statistic - n_f * (n_f + 1.0) * 0.25) / variance.sqrt();
    let p_value = match alternative {
        "two.sided" => (2.0 * standard_normal_survival(z.abs())?).clamp(0.0, 1.0),
        "less" => standard_normal_survival(-z)?,
        "greater" => standard_normal_survival(z)?,
        _ => unreachable!(),
    };
    if !z.is_finite() || !p_value.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let n = usize::try_from(n).map_err(|_| {
        EngineError::InvalidRequest("Wilcoxon sample size exceeds result-table range".to_owned())
    })?;
    let zero_differences = usize::try_from(zero_weight).map_err(|_| {
        EngineError::InvalidRequest(
            "Wilcoxon zero-difference count exceeds result-table range".to_owned(),
        )
    })?;
    let missing_total = missing_pairs;
    let warnings = if missing_total > 0 {
        vec![ResultWarning {
            code: "W_LISTWISE_DELETION".to_owned(),
            message_id: format!(
                "{missing_total} pasangan tidak lengkap dikeluarkan dari uji Wilcoxon."
            ),
            message_en: format!(
                "{missing_total} incomplete pairs were omitted from the Wilcoxon test."
            ),
        }]
    } else {
        Vec::new()
    };
    Ok((
        vec![ResultBlock::Table(TableBlock {
            id: "nonpar.wilcoxon".to_owned(),
            title: "Wilcoxon Signed-Rank Test".to_owned(),
            columns: vec![
                table_column("statistic", "V", "num", 8),
                table_column("p_value", "p-value", "p", 8),
                table_column("n", "N", "int", 0),
                table_column("zero_differences", "Zero differences", "int", 0),
            ],
            rows: vec![vec![
                TableCell::Number(Some(statistic)),
                TableCell::Number(Some(p_value)),
                TableCell::Integer(n),
                TableCell::Integer(zero_differences),
            ]],
            notes: vec![
                "V is the sum of positive signed ranks. Zero differences are discarded; inference uses the tie-corrected asymptotic normal approximation (exact=false, continuity=false).".to_owned(),
                format!("Alternative: {alternative}."),
            ],
        })],
        warnings,
    ))
}

fn run_spearman_correlation(
    dataset: &Dataset,
    request: &MethodRequest,
    options_effective: &BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    let variables = request.roles.get("variables").ok_or_else(|| {
        EngineError::InvalidRequest("required role variables is missing".to_owned())
    })?;
    if variables.len() != 2 || variables[0] == variables[1] {
        return Err(EngineError::InvalidRequest(
            "Spearman correlation requires two different numeric variables".to_owned(),
        ));
    }
    let first = dataset
        .column(&variables[0])
        .ok_or_else(|| EngineError::ColumnNotFound(variables[0].clone()))?;
    let second = dataset
        .column(&variables[1])
        .ok_or_else(|| EngineError::ColumnNotFound(variables[1].clone()))?;
    if first.data().len() != second.data().len() {
        return Err(EngineError::InvalidRequest(
            "Spearman variables must have the same number of rows".to_owned(),
        ));
    }
    let alternative = match options_effective.get("alternative") {
        Some(MethodOptionValue::String(value))
            if value == "two.sided" || value == "less" || value == "greater" =>
        {
            value.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "alternative must be two.sided, less, or greater".to_owned(),
            ));
        }
    };
    if !matches!(
        options_effective.get("exact"),
        Some(MethodOptionValue::Boolean(false))
    ) {
        return Err(EngineError::InvalidRequest(
            "Spearman currently supports only the asymptotic exact=false option".to_owned(),
        ));
    }
    if !matches!(
        options_effective.get("continuity"),
        Some(MethodOptionValue::Boolean(false))
    ) {
        return Err(EngineError::InvalidRequest(
            "Spearman currently supports continuity=false only".to_owned(),
        ));
    }
    let na_action = match options_effective.get("na_action") {
        Some(MethodOptionValue::String(value)) if value == "fail" || value == "omit" => {
            value.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "na_action must be either fail or omit".to_owned(),
            ));
        }
    };
    let frequency_weights = dataset_frequency_weights(dataset, cancelled)?;
    let mut values_x = Vec::new();
    let mut values_y = Vec::new();
    let mut weights = Vec::new();
    values_x
        .try_reserve_exact(first.data().len())
        .map_err(|_| EngineError::AllocationFailed)?;
    values_y
        .try_reserve_exact(first.data().len())
        .map_err(|_| EngineError::AllocationFailed)?;
    weights
        .try_reserve_exact(first.data().len())
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut effective_n = 0_u64;
    let mut missing_rows = 0_usize;
    for row in 0..first.data().len() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let weight = match frequency_weights.as_deref() {
            Some(row_weights) => match row_weights[row] {
                Some(weight) => weight,
                None => {
                    missing_rows = missing_rows.saturating_add(1);
                    continue;
                }
            },
            None => 1,
        };
        if weight == 0 {
            continue;
        }
        let (Some(x), Some(y)) = (
            numeric_value_at(first, row)?,
            numeric_value_at(second, row)?,
        ) else {
            missing_rows = missing_rows.saturating_add(1);
            continue;
        };
        effective_n = effective_n
            .checked_add(weight)
            .filter(|n| *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
            .ok_or_else(|| {
                EngineError::InvalidRequest(
                    "effective Spearman sample size exceeds supported count".to_owned(),
                )
            })?;
        values_x.push(x);
        values_y.push(y);
        weights.push(weight);
    }
    if na_action == "fail" && missing_rows > 0 {
        return Err(EngineError::InvalidRequest(format!(
            "Spearman variables {} and {} have {missing_rows} incomplete cases; use na_action=omit to exclude them",
            variables[0], variables[1]
        )));
    }
    if effective_n < 3 {
        return Err(EngineError::InvalidRequest(format!(
            "Spearman correlation test requires at least 3 complete observations; found {effective_n}"
        )));
    }
    let ranks_x = weighted_midranks(&values_x, &weights, cancelled)?;
    let ranks_y = weighted_midranks(&values_y, &weights, cancelled)?;
    let mut count = 0_u64;
    let mut mean_x = 0.0;
    let mut mean_y = 0.0;
    let mut sum_xx = 0.0;
    let mut sum_yy = 0.0;
    let mut sum_xy = 0.0;
    for index in 0..weights.len() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let weight = weights[index];
        let next_count = count + weight;
        let weight_f = weight as f64;
        let next_count_f = next_count as f64;
        let delta_x = ranks_x[index] - mean_x;
        let delta_y = ranks_y[index] - mean_y;
        let next_mean_x = mean_x + delta_x * weight_f / next_count_f;
        let next_mean_y = mean_y + delta_y * weight_f / next_count_f;
        sum_xx += weight_f * delta_x * (ranks_x[index] - next_mean_x);
        sum_yy += weight_f * delta_y * (ranks_y[index] - next_mean_y);
        sum_xy += weight_f * delta_x * (ranks_y[index] - next_mean_y);
        mean_x = next_mean_x;
        mean_y = next_mean_y;
        count = next_count;
    }
    if !sum_xx.is_finite() || !sum_yy.is_finite() || !sum_xy.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    if sum_xx <= 0.0 || sum_yy <= 0.0 {
        return Err(EngineError::InvalidRequest(
            "Spearman correlation is undefined when either variable is constant".to_owned(),
        ));
    }
    let correlation = (sum_xy / (sum_xx.sqrt() * sum_yy.sqrt())).clamp(-1.0, 1.0);
    let count_f = effective_n as f64;
    let denominator = (count_f.powi(3) - count_f) / 6.0;
    let statistic = denominator * (1.0 - correlation);
    let test_correlation = 1.0 - statistic / denominator;
    let degrees_freedom = effective_n - 2;
    let df = usize::try_from(degrees_freedom).map_err(|_| {
        EngineError::InvalidRequest(
            "Spearman degrees of freedom exceed the result-table range".to_owned(),
        )
    })?;
    let n = usize::try_from(effective_n).map_err(|_| {
        EngineError::InvalidRequest(
            "Spearman sample size exceeds the result-table integer range".to_owned(),
        )
    })?;
    let p_value = if test_correlation.abs() >= 1.0 {
        match alternative {
            "two.sided" => 0.0,
            "greater" if test_correlation > 0.0 => 0.0,
            "less" if test_correlation < 0.0 => 0.0,
            _ => 1.0,
        }
    } else {
        let t_statistic =
            test_correlation / ((1.0 - test_correlation.powi(2)) / degrees_freedom as f64).sqrt();
        let cdf = student_t_cdf(t_statistic, degrees_freedom as f64);
        match alternative {
            "two.sided" => 2.0 * cdf.min(1.0 - cdf),
            "less" => cdf,
            "greater" => 1.0 - cdf,
            _ => unreachable!("alternative is validated"),
        }
        .clamp(0.0, 1.0)
    };
    if !correlation.is_finite() || !statistic.is_finite() || !p_value.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let warnings = if missing_rows > 0 {
        vec![ResultWarning {
            code: "W_LISTWISE_DELETION".to_owned(),
            message_id: format!("{missing_rows} baris tidak lengkap dikeluarkan dari korelasi."),
            message_en: format!(
                "{missing_rows} incomplete rows were omitted from the correlation."
            ),
        }]
    } else {
        Vec::new()
    };
    Ok((
        vec![ResultBlock::Table(TableBlock {
            id: "correlation.spearman".to_owned(),
            title: "Spearman Rank Correlation".to_owned(),
            columns: vec![
                table_column("correlation", "Spearman rho", "num", 8),
                table_column("statistic", "S", "num", 8),
                table_column("df", "df", "int", 0),
                table_column("p_value", "p-value", "p", 8),
                table_column("n", "N", "int", 0),
            ],
            rows: vec![vec![
                TableCell::Number(Some(correlation)),
                TableCell::Number(Some(statistic)),
                TableCell::Integer(df),
                TableCell::Number(Some(p_value)),
                TableCell::Integer(n),
            ]],
            notes: vec![
                "Spearman's rho uses average ranks for tied values; S is the rank-difference statistic and inference uses R's asymptotic t approximation (exact=false, continuity=false)."
                    .to_owned(),
                format!("Alternative: {alternative}.")
            ],
        })],
        warnings,
    ))
}

#[derive(Debug, Default)]
struct KendallTieSummary {
    tied_pairs: f64,
    variance_term: f64,
    second_order_term: f64,
    third_order_term: f64,
}

fn kendall_tie_summary(
    values: &[f64],
    weights: &[u64],
    cancelled: Option<&AtomicBool>,
) -> Result<KendallTieSummary, EngineError> {
    let mut order = Vec::new();
    order
        .try_reserve_exact(values.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    order.extend(0..values.len());
    check_cancelled(cancelled)?;
    order.sort_by(|left, right| values[*left].total_cmp(&values[*right]));
    check_cancelled(cancelled)?;

    let mut result = KendallTieSummary::default();
    let mut start = 0;
    while start < order.len() {
        check_cancelled(cancelled)?;
        let value = values[order[start]];
        let mut end = start + 1;
        let mut tied_weight = weights[order[start]];
        while end < order.len() && values[order[end]] == value {
            tied_weight = tied_weight
                .checked_add(weights[order[end]])
                .ok_or_else(|| EngineError::InvalidRequest("tie frequency overflow".to_owned()))?;
            end += 1;
        }
        if tied_weight > 1 {
            let size = tied_weight as f64;
            let pair_factor = size * (size - 1.0);
            result.tied_pairs += pair_factor * 0.5;
            result.variance_term += pair_factor * (2.0 * size + 5.0);
            result.second_order_term += pair_factor;
            result.third_order_term += pair_factor * (size - 2.0);
        }
        start = end;
    }
    Ok(result)
}

struct FenwickCounts {
    tree: Vec<u64>,
}

impl FenwickCounts {
    fn new(size: usize) -> Result<Self, EngineError> {
        let mut tree = Vec::new();
        tree.try_reserve_exact(size.saturating_add(1))
            .map_err(|_| EngineError::AllocationFailed)?;
        tree.resize(size.saturating_add(1), 0);
        Ok(Self { tree })
    }

    fn prefix_sum(&self, mut end: usize) -> u64 {
        let mut total = 0_u64;
        while end > 0 {
            total += self.tree[end];
            end &= end - 1;
        }
        total
    }

    fn add(&mut self, index: usize, weight: u64) -> Result<(), EngineError> {
        let mut position = index + 1;
        while position < self.tree.len() {
            self.tree[position] = self.tree[position]
                .checked_add(weight)
                .ok_or_else(|| EngineError::InvalidRequest("rank frequency overflow".to_owned()))?;
            position += 1_usize << position.trailing_zeros();
        }
        Ok(())
    }
}

fn kendall_pair_difference(
    values_x: &[f64],
    values_y: &[f64],
    weights: &[u64],
    cancelled: Option<&AtomicBool>,
) -> Result<f64, EngineError> {
    let mut order_y = Vec::new();
    order_y
        .try_reserve_exact(values_y.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    order_y.extend(0..values_y.len());
    order_y.sort_by(|left, right| values_y[*left].total_cmp(&values_y[*right]));
    let mut y_ranks = Vec::new();
    y_ranks
        .try_reserve_exact(values_y.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    y_ranks.resize(values_y.len(), 0_usize);
    let mut unique_y = 0_usize;
    let mut previous_y: Option<f64> = None;
    for index in order_y {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        if previous_y.is_some_and(|value| values_y[index] != value) {
            unique_y += 1;
        }
        y_ranks[index] = unique_y;
        previous_y = Some(values_y[index]);
    }
    let mut order_x = Vec::new();
    order_x
        .try_reserve_exact(values_x.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    order_x.extend(0..values_x.len());
    check_cancelled(cancelled)?;
    order_x.sort_by(|left, right| values_x[*left].total_cmp(&values_x[*right]));
    check_cancelled(cancelled)?;

    let mut counts = FenwickCounts::new(unique_y.saturating_add(1))?;
    let mut cumulative_weight = 0_u64;
    let mut pair_difference = 0.0;
    let mut start = 0_usize;
    while start < order_x.len() {
        check_cancelled(cancelled)?;
        let value = values_x[order_x[start]];
        let mut end = start + 1;
        while end < order_x.len() && values_x[order_x[end]] == value {
            end += 1;
        }
        for &row in &order_x[start..end] {
            let rank = y_ranks[row];
            let less = counts.prefix_sum(rank);
            let at_most = counts.prefix_sum(rank + 1);
            let greater = cumulative_weight - at_most;
            pair_difference += weights[row] as f64 * (less as f64 - greater as f64);
        }
        for &row in &order_x[start..end] {
            counts.add(y_ranks[row], weights[row])?;
            cumulative_weight = cumulative_weight
                .checked_add(weights[row])
                .ok_or_else(|| EngineError::InvalidRequest("rank frequency overflow".to_owned()))?;
        }
        start = end;
    }
    Ok(pair_difference)
}

fn run_kendall_correlation(
    dataset: &Dataset,
    request: &MethodRequest,
    options_effective: &BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    let variables = request.roles.get("variables").ok_or_else(|| {
        EngineError::InvalidRequest("required role variables is missing".to_owned())
    })?;
    if variables.len() != 2 || variables[0] == variables[1] {
        return Err(EngineError::InvalidRequest(
            "Kendall correlation requires two different numeric variables".to_owned(),
        ));
    }
    let first = dataset
        .column(&variables[0])
        .ok_or_else(|| EngineError::ColumnNotFound(variables[0].clone()))?;
    let second = dataset
        .column(&variables[1])
        .ok_or_else(|| EngineError::ColumnNotFound(variables[1].clone()))?;
    if first.data().len() != second.data().len() {
        return Err(EngineError::InvalidRequest(
            "Kendall variables must have the same number of rows".to_owned(),
        ));
    }
    let alternative = match options_effective.get("alternative") {
        Some(MethodOptionValue::String(value))
            if value == "two.sided" || value == "less" || value == "greater" =>
        {
            value.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "alternative must be two.sided, less, or greater".to_owned(),
            ));
        }
    };
    if !matches!(
        options_effective.get("exact"),
        Some(MethodOptionValue::Boolean(false))
    ) {
        return Err(EngineError::InvalidRequest(
            "Kendall currently supports only the asymptotic exact=false option".to_owned(),
        ));
    }
    if !matches!(
        options_effective.get("continuity"),
        Some(MethodOptionValue::Boolean(false))
    ) {
        return Err(EngineError::InvalidRequest(
            "Kendall currently supports continuity=false only".to_owned(),
        ));
    }
    let na_action = match options_effective.get("na_action") {
        Some(MethodOptionValue::String(value)) if value == "fail" || value == "omit" => {
            value.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "na_action must be either fail or omit".to_owned(),
            ));
        }
    };
    let frequency_weights = dataset_frequency_weights(dataset, cancelled)?;
    let mut values_x = Vec::new();
    let mut values_y = Vec::new();
    let mut weights = Vec::new();
    values_x
        .try_reserve_exact(first.data().len())
        .map_err(|_| EngineError::AllocationFailed)?;
    values_y
        .try_reserve_exact(first.data().len())
        .map_err(|_| EngineError::AllocationFailed)?;
    weights
        .try_reserve_exact(first.data().len())
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut effective_n = 0_u64;
    let mut missing_rows = 0_usize;
    for row in 0..first.data().len() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let weight = match frequency_weights.as_deref() {
            Some(row_weights) => match row_weights[row] {
                Some(weight) => weight,
                None => {
                    missing_rows = missing_rows.saturating_add(1);
                    continue;
                }
            },
            None => 1,
        };
        if weight == 0 {
            continue;
        }
        let (Some(x), Some(y)) = (
            numeric_value_at(first, row)?,
            numeric_value_at(second, row)?,
        ) else {
            missing_rows = missing_rows.saturating_add(1);
            continue;
        };
        effective_n = effective_n
            .checked_add(weight)
            .filter(|n| *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
            .ok_or_else(|| {
                EngineError::InvalidRequest(
                    "effective Kendall sample size exceeds supported count".to_owned(),
                )
            })?;
        values_x.push(x);
        values_y.push(y);
        weights.push(weight);
    }
    if na_action == "fail" && missing_rows > 0 {
        return Err(EngineError::InvalidRequest(format!(
            "Kendall variables {} and {} have {missing_rows} incomplete cases; use na_action=omit to exclude them",
            variables[0], variables[1]
        )));
    }
    if effective_n < 3 {
        return Err(EngineError::InvalidRequest(format!(
            "Kendall correlation test requires at least 3 complete observations; found {effective_n}"
        )));
    }
    let x_ties = kendall_tie_summary(&values_x, &weights, cancelled)?;
    let y_ties = kendall_tie_summary(&values_y, &weights, cancelled)?;
    let pair_count = effective_n as f64 * (effective_n as f64 - 1.0) * 0.5;
    let denominator_x = pair_count - x_ties.tied_pairs;
    let denominator_y = pair_count - y_ties.tied_pairs;
    let denominator = (denominator_x * denominator_y).sqrt();
    if denominator <= 0.0 || !denominator.is_finite() {
        return Err(EngineError::InvalidRequest(
            "Kendall tau-b is undefined when either variable is constant".to_owned(),
        ));
    }
    let pair_difference = kendall_pair_difference(&values_x, &values_y, &weights, cancelled)?;
    let correlation = (pair_difference / denominator).clamp(-1.0, 1.0);
    let n = effective_n as f64;
    let variance = (n * (n - 1.0) * (2.0 * n + 5.0) - x_ties.variance_term - y_ties.variance_term)
        / 18.0
        + x_ties.second_order_term * y_ties.second_order_term / (2.0 * n * (n - 1.0))
        + x_ties.third_order_term * y_ties.third_order_term / (9.0 * n * (n - 1.0) * (n - 2.0));
    if !variance.is_finite() || variance <= 0.0 {
        return Err(EngineError::InvalidRequest(
            "Kendall asymptotic variance is not positive for these observations".to_owned(),
        ));
    }
    let statistic = pair_difference / variance.sqrt();
    let p_value = match alternative {
        "two.sided" => (2.0 * standard_normal_survival(statistic.abs())?).clamp(0.0, 1.0),
        "less" => standard_normal_survival(-statistic)?,
        "greater" => standard_normal_survival(statistic)?,
        _ => unreachable!("alternative is validated"),
    };
    if !correlation.is_finite() || !statistic.is_finite() || !p_value.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let n = usize::try_from(effective_n).map_err(|_| {
        EngineError::InvalidRequest(
            "Kendall sample size exceeds the result-table integer range".to_owned(),
        )
    })?;
    let warnings = if missing_rows > 0 {
        vec![ResultWarning {
            code: "W_LISTWISE_DELETION".to_owned(),
            message_id: format!("{missing_rows} baris tidak lengkap dikeluarkan dari korelasi."),
            message_en: format!(
                "{missing_rows} incomplete rows were omitted from the correlation."
            ),
        }]
    } else {
        Vec::new()
    };
    Ok((
        vec![ResultBlock::Table(TableBlock {
            id: "correlation.kendall_tau_b".to_owned(),
            title: "Kendall Tau-b Correlation".to_owned(),
            columns: vec![
                table_column("correlation", "Kendall tau-b", "num", 8),
                table_column("statistic", "z", "num", 8),
                table_column("p_value", "p-value", "p", 8),
                table_column("n", "N", "int", 0),
            ],
            rows: vec![vec![
                TableCell::Number(Some(correlation)),
                TableCell::Number(Some(statistic)),
                TableCell::Number(Some(p_value)),
                TableCell::Integer(n),
            ]],
            notes: vec![
                "Kendall tau-b corrects for ties; z uses the tie-adjusted asymptotic variance (exact=false, continuity=false).".to_owned(),
                format!("Alternative: {alternative}."),
            ],
        })],
        warnings,
    ))
}

fn run_cronbach_alpha(
    dataset: &Dataset,
    request: &MethodRequest,
    options_effective: &BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    let item_names = request
        .roles
        .get("items")
        .ok_or_else(|| EngineError::InvalidRequest("required role items is missing".to_owned()))?;
    if !(2..=64).contains(&item_names.len()) {
        return Err(EngineError::InvalidRequest(
            "Cronbach's alpha requires between 2 and 64 items".to_owned(),
        ));
    }
    for index in 0..item_names.len() {
        if item_names[..index].contains(&item_names[index]) {
            return Err(EngineError::InvalidRequest(
                "Cronbach's alpha item names must be distinct".to_owned(),
            ));
        }
    }
    let standardized = match options_effective.get("standardized") {
        Some(MethodOptionValue::Boolean(value)) => *value,
        _ => {
            return Err(EngineError::InvalidRequest(
                "standardized must be a Boolean".to_owned(),
            ));
        }
    };
    let na_action = match options_effective.get("na_action") {
        Some(MethodOptionValue::String(value)) if value == "fail" || value == "omit" => {
            value.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "na_action must be either fail or omit".to_owned(),
            ));
        }
    };
    let item_columns = item_names
        .iter()
        .map(|name| {
            dataset
                .column(name)
                .ok_or_else(|| EngineError::ColumnNotFound(name.clone()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let row_count = item_columns[0].data().len();
    if item_columns
        .iter()
        .any(|column| column.data().len() != row_count)
    {
        return Err(EngineError::InvalidRequest(
            "Cronbach's alpha items must have matching row counts".to_owned(),
        ));
    }
    let frequency_weights = dataset_frequency_weights(dataset, cancelled)?;
    let item_count = item_columns.len();
    let mut means = Vec::new();
    let mut sums_of_squares = Vec::new();
    let mut row_values = Vec::new();
    means
        .try_reserve_exact(item_count)
        .map_err(|_| EngineError::AllocationFailed)?;
    sums_of_squares
        .try_reserve_exact(item_count)
        .map_err(|_| EngineError::AllocationFailed)?;
    row_values
        .try_reserve_exact(item_count)
        .map_err(|_| EngineError::AllocationFailed)?;
    means.resize(item_count, 0.0);
    sums_of_squares.resize(item_count, 0.0);
    let mut next_means = Vec::new();
    next_means
        .try_reserve_exact(item_count)
        .map_err(|_| EngineError::AllocationFailed)?;
    next_means.resize(item_count, 0.0);
    let mut covariance = Vec::new();
    if standardized {
        let covariance_size = item_count
            .checked_mul(item_count)
            .ok_or(EngineError::AllocationFailed)?;
        covariance
            .try_reserve_exact(covariance_size)
            .map_err(|_| EngineError::AllocationFailed)?;
        covariance.resize(covariance_size, 0.0);
    }
    let mut effective_n = 0_u64;
    let mut missing_rows = 0_usize;
    let mut mean_total = 0.0;
    let mut sum_squares_total = 0.0;
    for row in 0..row_count {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let weight = match frequency_weights.as_deref() {
            Some(weights) => match weights[row] {
                Some(weight) => weight,
                None => {
                    missing_rows = missing_rows.saturating_add(1);
                    continue;
                }
            },
            None => 1,
        };
        if weight == 0 {
            continue;
        }
        row_values.clear();
        let mut complete = true;
        for column in &item_columns {
            match numeric_value_at(column, row)? {
                Some(value) => row_values.push(value),
                None => {
                    complete = false;
                    break;
                }
            }
        }
        if !complete {
            missing_rows = missing_rows.saturating_add(1);
            continue;
        }
        let next_n = effective_n
            .checked_add(weight)
            .filter(|n| *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
            .ok_or_else(|| {
                EngineError::InvalidRequest(
                    "effective Cronbach sample size exceeds supported count".to_owned(),
                )
            })?;
        let weight_f = weight as f64;
        let next_n_f = next_n as f64;
        let mut total_score = 0.0;
        for (index, value) in row_values.iter().copied().enumerate() {
            total_score += value;
            let delta = value - means[index];
            next_means[index] = means[index] + delta * weight_f / next_n_f;
            sums_of_squares[index] += weight_f * delta * (value - next_means[index]);
        }
        if !total_score.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index: row });
        }
        if standardized {
            for left in 0..item_count {
                let delta_left = row_values[left] - means[left];
                for right in left..item_count {
                    covariance[left * item_count + right] +=
                        weight_f * delta_left * (row_values[right] - next_means[right]);
                }
            }
        }
        let delta_total = total_score - mean_total;
        let next_mean_total = mean_total + delta_total * weight_f / next_n_f;
        sum_squares_total += weight_f * delta_total * (total_score - next_mean_total);
        means.copy_from_slice(&next_means);
        mean_total = next_mean_total;
        effective_n = next_n;
    }
    if na_action == "fail" && missing_rows > 0 {
        return Err(EngineError::InvalidRequest(format!(
            "Cronbach's alpha items have {missing_rows} incomplete cases; use na_action=omit to exclude them"
        )));
    }
    if effective_n < 2 {
        return Err(EngineError::InvalidRequest(format!(
            "Cronbach's alpha requires at least 2 complete observations; found {effective_n}"
        )));
    }
    let item_variances = sums_of_squares
        .iter()
        .map(|sum| *sum / (effective_n - 1) as f64)
        .collect::<Vec<_>>();
    let total_variance = sum_squares_total / (effective_n - 1) as f64;
    if !total_variance.is_finite() || total_variance <= 0.0 {
        return Err(EngineError::InvalidRequest(
            "Cronbach's alpha is undefined when the total score has zero variance".to_owned(),
        ));
    }
    let alpha = if standardized {
        if item_variances
            .iter()
            .any(|variance| !variance.is_finite() || *variance <= 0.0)
        {
            return Err(EngineError::InvalidRequest(
                "standardized Cronbach's alpha is undefined for a constant item".to_owned(),
            ));
        }
        let mut correlation_sum = 0.0;
        for left in 0..item_count {
            for right in left + 1..item_count {
                correlation_sum += covariance[left * item_count + right]
                    / (sums_of_squares[left] * sums_of_squares[right]).sqrt();
            }
        }
        let pair_count = (item_count * (item_count - 1) / 2) as f64;
        let mean_correlation = correlation_sum / pair_count;
        item_count as f64 * mean_correlation / (1.0 + (item_count - 1) as f64 * mean_correlation)
    } else {
        let item_variance_sum = item_variances.iter().sum::<f64>();
        item_count as f64 / (item_count - 1) as f64 * (1.0 - item_variance_sum / total_variance)
    };
    if !alpha.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let n = usize::try_from(effective_n).map_err(|_| {
        EngineError::InvalidRequest(
            "Cronbach sample size exceeds the result-table integer range".to_owned(),
        )
    })?;
    let warnings = if missing_rows > 0 {
        vec![ResultWarning {
            code: "W_LISTWISE_DELETION".to_owned(),
            message_id: format!(
                "{missing_rows} baris tidak lengkap dikeluarkan dari alfa Cronbach."
            ),
            message_en: format!(
                "{missing_rows} incomplete rows were omitted from Cronbach's alpha."
            ),
        }]
    } else {
        Vec::new()
    };
    Ok((
        vec![ResultBlock::Table(TableBlock {
            id: "reliability.cronbach_alpha".to_owned(),
            title: "Cronbach's Alpha".to_owned(),
            columns: vec![
                table_column("alpha", "Cronbach's alpha", "num", 8),
                table_column("n", "N", "int", 0),
                table_column("n_items", "Items", "int", 0),
            ],
            rows: vec![vec![
                TableCell::Number(Some(alpha)),
                TableCell::Integer(n),
                TableCell::Integer(item_count),
            ]],
            notes: vec![
                format!(
                    "Alpha type: {}.",
                    if standardized { "standardized" } else { "raw" }
                ),
                "Cronbach's alpha is computed on the common complete-case sample.".to_owned(),
            ],
        })],
        warnings,
    ))
}

fn correlation_from_weighted_residuals(
    left: &[f64],
    right: &[f64],
    weights: &[u64],
    cancelled: Option<&AtomicBool>,
) -> Result<f64, EngineError> {
    if left.len() != right.len() || left.len() != weights.len() {
        return Err(EngineError::InvalidRequest(
            "residuals and weights must have matching lengths".to_owned(),
        ));
    }
    let mut count = 0_u64;
    let mut mean_left = 0.0;
    let mut mean_right = 0.0;
    let mut sum_left = 0.0;
    let mut sum_right = 0.0;
    let mut sum_product = 0.0;
    for index in 0..left.len() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let weight = weights[index];
        let next_count = count.checked_add(weight).ok_or_else(|| {
            EngineError::InvalidRequest(
                "effective partial-correlation sample size overflow".to_owned(),
            )
        })?;
        let weight_f = weight as f64;
        let next_count_f = next_count as f64;
        let delta_left = left[index] - mean_left;
        let delta_right = right[index] - mean_right;
        let next_mean_left = mean_left + delta_left * weight_f / next_count_f;
        let next_mean_right = mean_right + delta_right * weight_f / next_count_f;
        sum_left += weight_f * delta_left * (left[index] - next_mean_left);
        sum_right += weight_f * delta_right * (right[index] - next_mean_right);
        sum_product += weight_f * delta_left * (right[index] - next_mean_right);
        mean_left = next_mean_left;
        mean_right = next_mean_right;
        count = next_count;
    }
    if sum_left <= 0.0 || sum_right <= 0.0 {
        return Err(EngineError::InvalidRequest(
            "partial correlation is undefined when either residual series is constant".to_owned(),
        ));
    }
    let correlation = (sum_product / (sum_left.sqrt() * sum_right.sqrt())).clamp(-1.0, 1.0);
    if !correlation.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    Ok(correlation)
}

fn run_partial_correlation(
    dataset: &Dataset,
    request: &MethodRequest,
    options_effective: &BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    let variables = request.roles.get("variables").ok_or_else(|| {
        EngineError::InvalidRequest("required role variables is missing".to_owned())
    })?;
    let controls = request.roles.get("controls").ok_or_else(|| {
        EngineError::InvalidRequest("required role controls is missing".to_owned())
    })?;
    if variables.len() != 2 || variables[0] == variables[1] {
        return Err(EngineError::InvalidRequest(
            "partial correlation requires two different outcome variables".to_owned(),
        ));
    }
    if controls.is_empty() || controls.len() > 64 {
        return Err(EngineError::InvalidRequest(
            "partial correlation requires between 1 and 64 control variables".to_owned(),
        ));
    }
    for control in controls {
        if variables.contains(control)
            || controls.iter().filter(|name| *name == control).count() > 1
        {
            return Err(EngineError::InvalidRequest(
                "variables and controls must contain distinct column names".to_owned(),
            ));
        }
    }
    if !matches!(
        options_effective.get("method"),
        Some(MethodOptionValue::String(method)) if method == "pearson"
    ) {
        return Err(EngineError::InvalidRequest(
            "partial correlation currently supports method=pearson only".to_owned(),
        ));
    }
    let alternative = match options_effective.get("alternative") {
        Some(MethodOptionValue::String(value))
            if value == "two.sided" || value == "less" || value == "greater" =>
        {
            value.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "alternative must be two.sided, less, or greater".to_owned(),
            ));
        }
    };
    let na_action = match options_effective.get("na_action") {
        Some(MethodOptionValue::String(value)) if value == "fail" || value == "omit" => {
            value.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "na_action must be either fail or omit".to_owned(),
            ));
        }
    };
    let x_column = dataset
        .column(&variables[0])
        .ok_or_else(|| EngineError::ColumnNotFound(variables[0].clone()))?;
    let y_column = dataset
        .column(&variables[1])
        .ok_or_else(|| EngineError::ColumnNotFound(variables[1].clone()))?;
    let control_columns = controls
        .iter()
        .map(|name| {
            dataset
                .column(name)
                .ok_or_else(|| EngineError::ColumnNotFound(name.clone()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let row_count = x_column.data().len();
    if y_column.data().len() != row_count
        || control_columns
            .iter()
            .any(|column| column.data().len() != row_count)
    {
        return Err(EngineError::InvalidRequest(
            "partial-correlation variables must have matching row counts".to_owned(),
        ));
    }
    let frequency_weights = dataset_frequency_weights(dataset, cancelled)?;
    let mut response_x = Vec::new();
    let mut response_y = Vec::new();
    let mut design_values = Vec::new();
    let mut complete_weights = Vec::new();
    response_x
        .try_reserve_exact(row_count)
        .map_err(|_| EngineError::AllocationFailed)?;
    response_y
        .try_reserve_exact(row_count)
        .map_err(|_| EngineError::AllocationFailed)?;
    design_values
        .try_reserve_exact(
            row_count
                .checked_mul(controls.len())
                .ok_or(EngineError::AllocationFailed)?,
        )
        .map_err(|_| EngineError::AllocationFailed)?;
    complete_weights
        .try_reserve_exact(row_count)
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut effective_n = 0_u64;
    let mut missing_rows = 0_usize;
    let mut row_controls = Vec::new();
    row_controls
        .try_reserve_exact(control_columns.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    for row in 0..row_count {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let weight = match frequency_weights.as_deref() {
            Some(weights) => match weights[row] {
                Some(weight) => weight,
                None => {
                    missing_rows = missing_rows.saturating_add(1);
                    continue;
                }
            },
            None => 1,
        };
        if weight == 0 {
            continue;
        }
        let (Some(x), Some(y)) = (
            numeric_value_at(x_column, row)?,
            numeric_value_at(y_column, row)?,
        ) else {
            missing_rows = missing_rows.saturating_add(1);
            continue;
        };
        row_controls.clear();
        let mut complete = true;
        for column in &control_columns {
            match numeric_value_at(column, row)? {
                Some(value) => row_controls.push(value),
                None => {
                    complete = false;
                    break;
                }
            }
        }
        if !complete {
            missing_rows = missing_rows.saturating_add(1);
            continue;
        }
        effective_n = effective_n
            .checked_add(weight)
            .filter(|n| *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
            .ok_or_else(|| {
                EngineError::InvalidRequest(
                    "effective partial-correlation sample size exceeds supported count".to_owned(),
                )
            })?;
        response_x.push(x);
        response_y.push(y);
        design_values.extend_from_slice(&row_controls);
        complete_weights.push(weight);
    }
    if na_action == "fail" && missing_rows > 0 {
        return Err(EngineError::InvalidRequest(format!(
            "partial-correlation variables and controls have {missing_rows} incomplete cases; use na_action=omit to exclude them"
        )));
    }
    let control_count = controls.len();
    let residual_df = effective_n
        .checked_sub(control_count as u64)
        .and_then(|df| df.checked_sub(2))
        .filter(|df| *df > 0)
        .ok_or_else(|| {
            EngineError::InvalidRequest(format!(
                "partial correlation requires more complete observations than controls plus 2; found N={effective_n}, controls={control_count}"
            ))
        })?;
    let predictors = Matrix::new(response_x.len(), control_count, design_values)?;
    let weighted_fit = frequency_weights.is_some();
    let fit_x = if weighted_fit {
        let weights = complete_weights
            .iter()
            .copied()
            .map(Some)
            .collect::<Vec<_>>();
        match cancelled {
            Some(flag) => fit_frequency_weighted_ols_cancellable(
                &predictors,
                &response_x,
                &weights,
                true,
                flag,
            )?,
            None => fit_frequency_weighted_ols(&predictors, &response_x, &weights, true)?,
        }
    } else {
        match cancelled {
            Some(flag) => fit_ols_cancellable(&predictors, &response_x, true, flag)?,
            None => fit_ols(&predictors, &response_x, true)?,
        }
    };
    let fit_y = if weighted_fit {
        let weights = complete_weights
            .iter()
            .copied()
            .map(Some)
            .collect::<Vec<_>>();
        match cancelled {
            Some(flag) => fit_frequency_weighted_ols_cancellable(
                &predictors,
                &response_y,
                &weights,
                true,
                flag,
            )?,
            None => fit_frequency_weighted_ols(&predictors, &response_y, &weights, true)?,
        }
    } else {
        match cancelled {
            Some(flag) => fit_ols_cancellable(&predictors, &response_y, true, flag)?,
            None => fit_ols(&predictors, &response_y, true)?,
        }
    };
    let correlation = correlation_from_weighted_residuals(
        &fit_x.residuals,
        &fit_y.residuals,
        &complete_weights,
        cancelled,
    )?;
    let df = usize::try_from(residual_df).map_err(|_| {
        EngineError::InvalidRequest(
            "partial-correlation degrees of freedom exceed the result-table range".to_owned(),
        )
    })?;
    let n = usize::try_from(effective_n).map_err(|_| {
        EngineError::InvalidRequest(
            "partial-correlation sample size exceeds the result-table integer range".to_owned(),
        )
    })?;
    let statistic = if correlation.abs() >= 1.0 {
        return Err(EngineError::InvalidRequest(
            "partial-correlation t statistic is undefined for a perfect residual correlation"
                .to_owned(),
        ));
    } else {
        correlation * (residual_df as f64 / (1.0 - correlation * correlation)).sqrt()
    };
    let cdf = student_t_cdf(statistic, residual_df as f64);
    let p_value = match alternative {
        "two.sided" => 2.0 * cdf.min(1.0 - cdf),
        "less" => cdf,
        "greater" => 1.0 - cdf,
        _ => unreachable!("alternative is validated"),
    }
    .clamp(0.0, 1.0);
    if !correlation.is_finite() || !statistic.is_finite() || !p_value.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let warnings = if missing_rows > 0 {
        vec![ResultWarning {
            code: "W_LISTWISE_DELETION".to_owned(),
            message_id: format!(
                "{missing_rows} baris tidak lengkap dikeluarkan dari korelasi parsial."
            ),
            message_en: format!(
                "{missing_rows} incomplete rows were omitted from the partial correlation."
            ),
        }]
    } else {
        Vec::new()
    };
    Ok((
        vec![ResultBlock::Table(TableBlock {
            id: "correlation.partial".to_owned(),
            title: "Pearson Partial Correlation".to_owned(),
            columns: vec![
                table_column("correlation", "Partial correlation", "num", 8),
                table_column("statistic", "t", "num", 8),
                table_column("df", "df", "int", 0),
                table_column("p_value", "p-value", "p", 8),
                table_column("n", "N", "int", 0),
            ],
            rows: vec![vec![
                TableCell::Number(Some(correlation)),
                TableCell::Number(Some(statistic)),
                TableCell::Integer(df),
                TableCell::Number(Some(p_value)),
                TableCell::Integer(n),
            ]],
            notes: vec![
                "Pearson partial correlation is computed as the correlation between residuals from linear regression on all control variables.".to_owned(),
                format!("Controls: {}; alternative: {alternative}.", controls.join(", ")),
            ],
        })],
        warnings,
    ))
}

const MAX_CROSSTAB_CATEGORIES: usize = 64;

fn run_crosstabs(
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
        warnings.push(ResultWarning { code: "W_CHI_SQUARE_EXPECTED_LT5".into(), message_id: format!("{sparse} sel memiliki frekuensi harapan di bawah 5.") , message_en: format!("{sparse} cells have expected counts below 5; the chi-square approximation may be inaccurate.") });
    }
    check_cancelled(cancelled)?;
    Ok((blocks, warnings))
}

fn category_at(column: &Column, row: usize) -> Option<Value> {
    let value = match column.data() {
        ColumnData::F64(v) => v.get(row).copied().flatten().map(Value::F64),
        ColumnData::I64(v) => v.get(row).copied().flatten().map(Value::I64),
        ColumnData::Str(v) => v.get(row).cloned().flatten().map(Value::Str),
        ColumnData::Bool(v) => v.get(row).copied().flatten().map(Value::Bool),
        ColumnData::Date(v) => v.get(row).copied().flatten().map(Value::Date),
        ColumnData::DateTime(v) => v.get(row).copied().flatten().map(Value::DateTime),
    }?;
    (!column.user_missing().contains(&value)).then_some(value)
}
fn category_cmp(a: &Value, b: &Value) -> std::cmp::Ordering {
    use std::cmp::Ordering::*;
    match (a, b) {
        (Value::F64(a), Value::F64(b)) if a == b => Equal,
        (Value::F64(a), Value::F64(b)) => a.total_cmp(b),
        (Value::I64(a), Value::I64(b)) => a.cmp(b),
        (Value::Str(a), Value::Str(b)) => a.cmp(b),
        (Value::Bool(a), Value::Bool(b)) => a.cmp(b),
        (Value::Date(a), Value::Date(b)) => a.cmp(b),
        (Value::DateTime(a), Value::DateTime(b)) => a.cmp(b),
        _ => match a.data_type().to_string().cmp(&b.data_type().to_string()) {
            Equal => Equal,
            x => x,
        },
    }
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
fn category_label(column: &Column, value: &Value) -> String {
    let key = match value {
        Value::F64(v) => {
            if *v == 0.0 {
                "f64:0".to_owned()
            } else {
                format!("f64:{:016x}", v.to_bits())
            }
        }
        Value::I64(v) => format!("i64:{v}"),
        Value::Str(v) => format!("str:{v}"),
        Value::Bool(v) => format!("bool:{v}"),
        Value::Date(v) => format!("date:{v}"),
        Value::DateTime(v) => format!("datetime:{v}"),
    };
    column
        .value_labels()
        .get(&key)
        .cloned()
        .unwrap_or_else(|| match value {
            Value::F64(v) => v.to_string(),
            Value::I64(v) => v.to_string(),
            Value::Str(v) => v.clone(),
            Value::Bool(v) => v.to_string(),
            Value::Date(v) => v.to_string(),
            Value::DateTime(v) => v.to_string(),
        })
}
fn gamma_q(a: f64, x: f64) -> Option<f64> {
    if !(a > 0.0 && x >= 0.0 && a.is_finite() && x.is_finite()) {
        return None;
    }
    if x == 0.0 {
        return Some(1.0);
    }
    let scale = (-x + a * x.ln() - log_gamma(a)).exp();
    if x < a + 1.0 {
        let mut term = 1.0 / a;
        let mut sum = term;
        let mut ap = a;
        for _ in 0..100000 {
            ap += 1.0;
            term *= x / ap;
            sum += term;
            if term.abs() < sum.abs() * 1e-14 {
                break;
            }
        }
        Some((1.0 - sum * scale).clamp(0.0, 1.0))
    } else {
        let mut b = x + 1.0 - a;
        let mut c = 1e300;
        let mut d = 1.0 / b;
        let mut h = d;
        for i in 1..100000 {
            let an = -(i as f64) * (i as f64 - a);
            b += 2.0;
            d = an * d + b;
            if d.abs() < 1e-300 {
                d = 1e-300;
            }
            c = b + an / c;
            if c.abs() < 1e-300 {
                c = 1e-300;
            }
            d = 1.0 / d;
            let delta = d * c;
            h *= delta;
            if (delta - 1.0).abs() < 1e-14 {
                break;
            }
        }
        Some((scale * h).clamp(0.0, 1.0))
    }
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
            - log_gamma((n - column_total - row_total + x) as f64 + 1.0)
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

fn collect_ttest_sample(
    column: &Column,
    frequency_weights: Option<&[Option<u64>]>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<(f64, u64)>, usize), EngineError> {
    let mut observations = Vec::new();
    observations
        .try_reserve_exact(column.data().len())
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut missing = 0usize;
    for row in 0..column.data().len() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let weight = match frequency_weights {
            Some(weights) => match weights[row] {
                Some(weight) => weight,
                None => {
                    missing = missing.saturating_add(1);
                    continue;
                }
            },
            None => 1,
        };
        if weight == 0 {
            continue;
        }
        match numeric_value_at(column, row)? {
            Some(value) => observations.push((value, weight)),
            None => missing = missing.saturating_add(1),
        }
    }
    Ok((observations, missing))
}

fn ttest_sample_moments(
    observations: &[(f64, u64)],
    name: &str,
) -> Result<(u64, f64, f64), EngineError> {
    let n = observations
        .iter()
        .try_fold(0_u64, |sum, (_, weight)| sum.checked_add(*weight))
        .filter(|n| *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
        .ok_or_else(|| {
            EngineError::InvalidRequest(
                "effective t-test sample size exceeds supported count".to_owned(),
            )
        })?;
    if n < 2 {
        return Err(EngineError::InvalidRequest(format!(
            "independent t-test requires at least 2 effective observations in each group; {name} has {n}"
        )));
    }
    let mean = observations
        .iter()
        .map(|(value, weight)| value * *weight as f64)
        .sum::<f64>()
        / n as f64;
    if !mean.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let variance = observations
        .iter()
        .map(|(value, weight)| *weight as f64 * (*value - mean).powi(2))
        .sum::<f64>()
        / (n - 1) as f64;
    if !variance.is_finite() || variance < 0.0 {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    Ok((n, mean, variance))
}

fn run_paired_ttest(
    dataset: &Dataset,
    request: &MethodRequest,
    options_effective: &BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    let first_name = request
        .roles
        .get("first")
        .and_then(|values| values.first())
        .ok_or_else(|| EngineError::InvalidRequest("required role first is missing".to_owned()))?;
    let second_name = request
        .roles
        .get("second")
        .and_then(|values| values.first())
        .ok_or_else(|| EngineError::InvalidRequest("required role second is missing".to_owned()))?;
    if first_name == second_name {
        return Err(EngineError::InvalidRequest(
            "first and second must refer to different columns".to_owned(),
        ));
    }
    let first_column = dataset
        .column(first_name)
        .ok_or_else(|| EngineError::ColumnNotFound(first_name.clone()))?;
    let second_column = dataset
        .column(second_name)
        .ok_or_else(|| EngineError::ColumnNotFound(second_name.clone()))?;
    if first_column.data().len() != second_column.data().len() {
        return Err(EngineError::InvalidRequest(
            "paired measurements must have the same number of rows".to_owned(),
        ));
    }

    let alternative = match options_effective.get("alternative") {
        Some(MethodOptionValue::String(value))
            if value == "two.sided" || value == "less" || value == "greater" =>
        {
            value.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "alternative must be two.sided, less, or greater".to_owned(),
            ));
        }
    };
    let confidence = match options_effective.get("confidence") {
        Some(MethodOptionValue::Number(value))
            if value.is_finite() && *value > 0.0 && *value < 1.0 =>
        {
            *value
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "confidence must be greater than zero and less than one".to_owned(),
            ));
        }
    };
    let na_action = match options_effective.get("na_action") {
        Some(MethodOptionValue::String(value)) if value == "fail" || value == "omit" => {
            value.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "na_action must be either fail or omit".to_owned(),
            ));
        }
    };

    let frequency_weights = dataset_frequency_weights(dataset, cancelled)?;
    let mut differences = Vec::new();
    differences
        .try_reserve_exact(first_column.data().len())
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut sum_first = 0.0;
    let mut sum_second = 0.0;
    let mut effective_n = 0_u64;
    let mut missing = 0_usize;
    for row in 0..first_column.data().len() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let weight = match frequency_weights.as_deref() {
            Some(weights) => match weights[row] {
                Some(weight) => weight,
                None => {
                    missing = missing.saturating_add(1);
                    continue;
                }
            },
            None => 1,
        };
        if weight == 0 {
            continue;
        }
        let first = numeric_value_at(first_column, row)?;
        let second = numeric_value_at(second_column, row)?;
        match (first, second) {
            (Some(first), Some(second)) => {
                effective_n = effective_n
                    .checked_add(weight)
                    .filter(|n| *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
                    .ok_or_else(|| {
                        EngineError::InvalidRequest(
                            "effective paired t-test sample size exceeds supported count"
                                .to_owned(),
                        )
                    })?;
                sum_first += first * weight as f64;
                sum_second += second * weight as f64;
                differences.push((first - second, weight));
            }
            _ => missing = missing.saturating_add(1),
        }
    }
    if na_action == "fail" && missing > 0 {
        return Err(EngineError::InvalidRequest(format!(
            "paired measurements {first_name} and {second_name} have {missing} incomplete cases; use na_action=omit to exclude them"
        )));
    }
    if effective_n < 2 {
        return Err(EngineError::InvalidRequest(format!(
            "paired t-test requires at least 2 complete pairs; found {effective_n}"
        )));
    }

    let mean_difference = differences
        .iter()
        .map(|(difference, weight)| difference * *weight as f64)
        .sum::<f64>()
        / effective_n as f64;
    let variance = differences
        .iter()
        .map(|(difference, weight)| *weight as f64 * (*difference - mean_difference).powi(2))
        .sum::<f64>()
        / (effective_n - 1) as f64;
    if !mean_difference.is_finite() || !variance.is_finite() || variance <= 0.0 {
        return Err(EngineError::InvalidRequest(
            "paired t-test is undefined for constant or numerically degenerate differences"
                .to_owned(),
        ));
    }
    let df = (effective_n - 1) as f64;
    let standard_error = (variance / effective_n as f64).sqrt();
    let statistic = mean_difference / standard_error;
    let cdf = student_t_cdf(statistic, df);
    let p_value = match alternative {
        "two.sided" => (2.0 * cdf.min(1.0 - cdf)).clamp(0.0, 1.0),
        "less" => cdf.clamp(0.0, 1.0),
        "greater" => (1.0 - cdf).clamp(0.0, 1.0),
        _ => unreachable!("alternative is validated"),
    };
    let critical_probability = if alternative == "two.sided" {
        0.5 + confidence * 0.5
    } else {
        confidence
    };
    let critical = student_t_quantile(critical_probability, df);
    if !statistic.is_finite() || !p_value.is_finite() || !critical.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let (ci_lower, ci_upper) = match alternative {
        "two.sided" => {
            let margin = critical * standard_error;
            (
                Some(mean_difference - margin),
                Some(mean_difference + margin),
            )
        }
        "less" => (None, Some(mean_difference + critical * standard_error)),
        "greater" => (Some(mean_difference - critical * standard_error), None),
        _ => unreachable!("alternative is validated"),
    };
    let warnings = if missing > 0 {
        vec![ResultWarning {
            code: "W_LISTWISE_DELETION".to_owned(),
            message_id: format!(
                "Pasangan dengan nilai hilang dikeluarkan dari {first_name} atau {second_name}."
            ),
            message_en: format!(
                "Pairs with missing values were omitted from {first_name} or {second_name}."
            ),
        }]
    } else {
        Vec::new()
    };
    let n_pairs = usize::try_from(effective_n).map_err(|_| {
        EngineError::InvalidRequest(
            "paired t-test sample size exceeds the result-table integer range".to_owned(),
        )
    })?;
    let mean_first = sum_first / effective_n as f64;
    let mean_second = sum_second / effective_n as f64;
    if !mean_first.is_finite() || !mean_second.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }

    Ok((
        vec![ResultBlock::Table(TableBlock {
            id: "ttest.paired".to_owned(),
            title: "Paired Student t-Test".to_owned(),
            columns: vec![
                table_column("first", "First measurement", "text", 0),
                table_column("second", "Second measurement", "text", 0),
                table_column("n_pairs", "Complete pairs", "int", 0),
                table_column("missing", "Incomplete pairs", "int", 0),
                table_column("mean_first", "Mean first", "num", 8),
                table_column("mean_second", "Mean second", "num", 8),
                table_column("mean_difference", "Mean difference (first - second)", "num", 8),
                table_column("statistic", "t", "num", 8),
                table_column("df", "df", "num", 8),
                table_column("p_value", "p-value", "p", 8),
                table_column("ci_lower", "CI lower", "num", 8),
                table_column("ci_upper", "CI upper", "num", 8),
            ],
            rows: vec![vec![
                TableCell::Text(first_name.clone()),
                TableCell::Text(second_name.clone()),
                TableCell::Integer(n_pairs),
                TableCell::Integer(missing),
                TableCell::Number(Some(mean_first)),
                TableCell::Number(Some(mean_second)),
                TableCell::Number(Some(mean_difference)),
                TableCell::Number(Some(statistic)),
                TableCell::Number(Some(df)),
                TableCell::Number(Some(p_value)),
                TableCell::Number(ci_lower),
                TableCell::Number(ci_upper),
            ]],
            notes: vec![
                "The statistic is computed on within-pair differences (first minus second)."
                    .to_owned(),
                "Integer frequency weights are handled as replicated pairs without expanding stored rows."
                    .to_owned(),
            ],
        })],
        warnings,
    ))
}

fn run_independent_ttest(
    dataset: &Dataset,
    request: &MethodRequest,
    options_effective: &BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    let group_a_name = request
        .roles
        .get("group_a")
        .and_then(|values| values.first())
        .ok_or_else(|| {
            EngineError::InvalidRequest("required role group_a is missing".to_owned())
        })?;
    let group_b_name = request
        .roles
        .get("group_b")
        .and_then(|values| values.first())
        .ok_or_else(|| {
            EngineError::InvalidRequest("required role group_b is missing".to_owned())
        })?;
    if group_a_name == group_b_name {
        return Err(EngineError::InvalidRequest(
            "group_a and group_b must refer to different columns".to_owned(),
        ));
    }
    let group_a_column = dataset
        .column(group_a_name)
        .ok_or_else(|| EngineError::ColumnNotFound(group_a_name.clone()))?;
    let group_b_column = dataset
        .column(group_b_name)
        .ok_or_else(|| EngineError::ColumnNotFound(group_b_name.clone()))?;
    let var_equal = match options_effective.get("var_equal") {
        Some(MethodOptionValue::Boolean(value)) => *value,
        _ => {
            return Err(EngineError::InvalidRequest(
                "var_equal must be boolean".to_owned(),
            ))
        }
    };
    let alternative = match options_effective.get("alternative") {
        Some(MethodOptionValue::String(value))
            if value == "two.sided" || value == "less" || value == "greater" =>
        {
            value.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "alternative must be two.sided, less, or greater".to_owned(),
            ))
        }
    };
    let confidence = match options_effective.get("confidence") {
        Some(MethodOptionValue::Number(value))
            if value.is_finite() && *value > 0.0 && *value < 1.0 =>
        {
            *value
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "confidence must be greater than zero and less than one".to_owned(),
            ))
        }
    };
    let na_action = match options_effective.get("na_action") {
        Some(MethodOptionValue::String(value)) if value == "fail" || value == "omit" => {
            value.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "na_action must be either fail or omit".to_owned(),
            ))
        }
    };
    let frequency_weights = dataset_frequency_weights(dataset, cancelled)?;
    let (observations_a, missing_a) =
        collect_ttest_sample(group_a_column, frequency_weights.as_deref(), cancelled)?;
    let (observations_b, missing_b) =
        collect_ttest_sample(group_b_column, frequency_weights.as_deref(), cancelled)?;
    if na_action == "fail" && (missing_a > 0 || missing_b > 0) {
        return Err(EngineError::InvalidRequest(format!(
            "group_a {group_a_name} has {missing_a} missing cases and group_b {group_b_name} has {missing_b}; use na_action=omit to exclude missing values"
        )));
    }
    let (n_a, mean_a, variance_a) = ttest_sample_moments(&observations_a, group_a_name)?;
    let (n_b, mean_b, variance_b) = ttest_sample_moments(&observations_b, group_b_name)?;
    let (standard_error, df) = if var_equal {
        let residual_df = n_a + n_b - 2;
        let pooled_variance =
            ((n_a - 1) as f64 * variance_a + (n_b - 1) as f64 * variance_b) / residual_df as f64;
        (
            (pooled_variance * (1.0 / n_a as f64 + 1.0 / n_b as f64)).sqrt(),
            residual_df as f64,
        )
    } else {
        let component_a = variance_a / n_a as f64;
        let component_b = variance_b / n_b as f64;
        let standard_error_squared = component_a + component_b;
        let denominator =
            component_a.powi(2) / (n_a - 1) as f64 + component_b.powi(2) / (n_b - 1) as f64;
        if denominator <= 0.0 || !denominator.is_finite() {
            return Err(EngineError::InvalidRequest(
                "Welch degrees of freedom are undefined for these samples".to_owned(),
            ));
        }
        (
            standard_error_squared.sqrt(),
            standard_error_squared.powi(2) / denominator,
        )
    };
    if !standard_error.is_finite() || standard_error <= 0.0 || !df.is_finite() || df <= 0.0 {
        return Err(EngineError::InvalidRequest(
            "independent t-test is undefined for constant or numerically degenerate samples"
                .to_owned(),
        ));
    }
    let mean_difference = mean_a - mean_b;
    let statistic = mean_difference / standard_error;
    let cdf = student_t_cdf(statistic, df);
    let p_value = match alternative {
        "two.sided" => (2.0 * cdf.min(1.0 - cdf)).clamp(0.0, 1.0),
        "less" => cdf.clamp(0.0, 1.0),
        "greater" => (1.0 - cdf).clamp(0.0, 1.0),
        _ => unreachable!("alternative is validated"),
    };
    let critical_probability = if alternative == "two.sided" {
        0.5 + confidence * 0.5
    } else {
        confidence
    };
    let critical = student_t_quantile(critical_probability, df);
    if !critical.is_finite() || !statistic.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let (ci_lower, ci_upper) = match alternative {
        "two.sided" => {
            let margin = critical * standard_error;
            (
                Some(mean_difference - margin),
                Some(mean_difference + margin),
            )
        }
        "less" => (None, Some(mean_difference + critical * standard_error)),
        "greater" => (Some(mean_difference - critical * standard_error), None),
        _ => unreachable!("alternative is validated"),
    };
    let warnings = if missing_a + missing_b > 0 {
        vec![ResultWarning {
            code: "W_LISTWISE_DELETION".to_owned(),
            message_id: format!(
                "Nilai hilang dikeluarkan dari {group_a_name} atau {group_b_name}."
            ),
            message_en: format!(
                "Missing values were omitted from {group_a_name} or {group_b_name}."
            ),
        }]
    } else {
        Vec::new()
    };
    Ok((vec![ResultBlock::Table(TableBlock {
        id: "ttest.independent".to_owned(),
        title: "Independent Samples Student t-Test".to_owned(),
        columns: vec![
            table_column("group_a", "Group A", "text", 0),
            table_column("group_b", "Group B", "text", 0),
            table_column("n_a", "N A", "num", 0),
            table_column("n_b", "N B", "num", 0),
            table_column("missing_a", "Missing A", "int", 0),
            table_column("missing_b", "Missing B", "int", 0),
            table_column("mean_a", "Mean A", "num", 8),
            table_column("mean_b", "Mean B", "num", 8),
            table_column("mean_difference", "Mean difference", "num", 8),
            table_column("statistic", "t", "num", 8),
            table_column("df", "df", "num", 8),
            table_column("p_value", "p-value", "p", 8),
            table_column("ci_lower", "CI lower", "num", 8),
            table_column("ci_upper", "CI upper", "num", 8),
        ],
        rows: vec![vec![
            TableCell::Text(group_a_name.clone()),
            TableCell::Text(group_b_name.clone()),
            TableCell::Number(Some(n_a as f64)),
            TableCell::Number(Some(n_b as f64)),
            TableCell::Integer(missing_a),
            TableCell::Integer(missing_b),
            TableCell::Number(Some(mean_a)),
            TableCell::Number(Some(mean_b)),
            TableCell::Number(Some(mean_difference)),
            TableCell::Number(Some(statistic)),
            TableCell::Number(Some(df)),
            TableCell::Number(Some(p_value)),
            TableCell::Number(ci_lower),
            TableCell::Number(ci_upper),
        ]],
        notes: vec![
            if var_equal { "Pooled-variance Student t-test used.".to_owned() } else { "Welch-Satterthwaite t-test used; equal population variances are not assumed.".to_owned() },
            "Integer frequency weights are handled as replicated observations without expanding stored rows.".to_owned(),
        ],
    })], warnings))
}

fn run_one_sample_ttest(
    dataset: &Dataset,
    request: &MethodRequest,
    options_effective: &BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    let variables = request.roles.get("variables").ok_or_else(|| {
        EngineError::InvalidRequest("required role variables is missing".to_owned())
    })?;
    let mu = match options_effective.get("mu") {
        Some(MethodOptionValue::Number(value)) if value.is_finite() => *value,
        _ => {
            return Err(EngineError::InvalidRequest(
                "mu must be a finite number".to_owned(),
            ))
        }
    };
    let alternative = match options_effective.get("alternative") {
        Some(MethodOptionValue::String(value))
            if value == "two.sided" || value == "less" || value == "greater" =>
        {
            value.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "alternative must be two.sided, less, or greater".to_owned(),
            ))
        }
    };
    let confidence = match options_effective.get("confidence") {
        Some(MethodOptionValue::Number(value))
            if value.is_finite() && *value > 0.0 && *value < 1.0 =>
        {
            *value
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "confidence must be greater than zero and less than one".to_owned(),
            ))
        }
    };
    let na_action = match options_effective.get("na_action") {
        Some(MethodOptionValue::String(value)) if value == "fail" || value == "omit" => {
            value.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "na_action must be either fail or omit".to_owned(),
            ))
        }
    };
    let frequency_weights = dataset_frequency_weights(dataset, cancelled)?;
    let mut rows = Vec::new();
    rows.try_reserve_exact(variables.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut warnings = Vec::new();
    for name in variables {
        check_cancelled(cancelled)?;
        let column = dataset
            .column(name)
            .ok_or_else(|| EngineError::ColumnNotFound(name.clone()))?;
        let mut values: Vec<(f64, u64)> = Vec::new();
        values
            .try_reserve_exact(column.data().len())
            .map_err(|_| EngineError::AllocationFailed)?;
        let mut missing = 0usize;
        let mut effective_n = 0u64;
        let mut weighted_sum = 0.0;
        for row in 0..column.data().len() {
            if row & 1023 == 0 {
                check_cancelled(cancelled)?;
            }
            let weight = match frequency_weights.as_deref() {
                Some(weights) => match weights[row] {
                    Some(weight) => weight,
                    None => {
                        missing = missing.saturating_add(1);
                        continue;
                    }
                },
                None => 1,
            };
            if weight == 0 {
                continue;
            }
            let Some(value) = numeric_value_at(column, row)? else {
                missing = missing.saturating_add(1);
                continue;
            };
            effective_n = effective_n
                .checked_add(weight)
                .filter(|n| *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
                .ok_or_else(|| {
                    EngineError::InvalidRequest(
                        "effective one-sample t-test N exceeds supported count".to_owned(),
                    )
                })?;
            weighted_sum += value * weight as f64;
            values.push((value, weight));
        }
        if na_action == "fail" && missing > 0 {
            return Err(EngineError::InvalidRequest(format!(
                "column {name} contains {missing} missing cases; use na_action=omit to exclude them"
            )));
        }
        if effective_n < 2 {
            return Err(EngineError::InvalidRequest(format!(
                "one-sample t-test requires at least 2 effective observations for {name}"
            )));
        }
        let mean = weighted_sum / effective_n as f64;
        if !mean.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index: 0 });
        }
        let sum_squares = values
            .iter()
            .map(|(value, weight)| *weight as f64 * (*value - mean).powi(2))
            .sum::<f64>();
        let variance = sum_squares / (effective_n - 1) as f64;
        let standard_error = (variance / effective_n as f64).sqrt();
        if !variance.is_finite()
            || variance <= 0.0
            || !standard_error.is_finite()
            || standard_error <= 0.0
        {
            return Err(EngineError::InvalidRequest(format!(
                "one-sample t-test is undefined for a constant or numerically degenerate column {name}"
            )));
        }
        let statistic = (mean - mu) / standard_error;
        if !statistic.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index: 0 });
        }
        let df = effective_n - 1;
        let cdf = student_t_cdf(statistic, df as f64);
        let p_value = match alternative {
            "two.sided" => (2.0 * cdf.min(1.0 - cdf)).clamp(0.0, 1.0),
            "less" => cdf.clamp(0.0, 1.0),
            "greater" => (1.0 - cdf).clamp(0.0, 1.0),
            _ => unreachable!("alternative is validated"),
        };
        let critical_probability = if alternative == "two.sided" {
            0.5 + confidence * 0.5
        } else {
            confidence
        };
        let critical = student_t_quantile(critical_probability, df as f64);
        if !critical.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index: 0 });
        }
        let (ci_lower, ci_upper) = match alternative {
            "two.sided" => {
                let margin = critical * standard_error;
                (Some(mean - margin), Some(mean + margin))
            }
            "less" => (None, Some(mean + critical * standard_error)),
            "greater" => (Some(mean - critical * standard_error), None),
            _ => unreachable!("alternative is validated"),
        };
        rows.push(vec![
            TableCell::Text(name.clone()),
            TableCell::Number(Some(effective_n as f64)),
            TableCell::Integer(missing),
            TableCell::Number(Some(mean)),
            TableCell::Number(Some(mean - mu)),
            TableCell::Number(Some(statistic)),
            TableCell::Number(Some(df as f64)),
            TableCell::Number(Some(p_value)),
            TableCell::Number(ci_lower),
            TableCell::Number(ci_upper),
        ]);
        if missing > 0 {
            warnings.push(ResultWarning {
                code: "W_LISTWISE_DELETION".to_owned(),
                message_id: format!("{missing} baris dengan nilai hilang pada {name} dikeluarkan."),
                message_en: format!("{missing} rows with missing values in {name} were omitted."),
            });
        }
    }
    Ok((vec![ResultBlock::Table(TableBlock {
        id: "ttest.one_sample".to_owned(),
        title: "One-Sample Student t-Test".to_owned(),
        columns: vec![
            table_column("variable", "Variable", "text", 0),
            table_column("n", "N", "int", 0),
            table_column("missing", "Missing", "int", 0),
            table_column("mean", "Mean", "num", 8),
            table_column("mean_difference", "Mean difference", "num", 8),
            table_column("statistic", "t", "num", 8),
            table_column("df", "df", "num", 0),
            table_column("p_value", "p-value", "p", 8),
            table_column("ci_lower", "CI lower", "num", 8),
            table_column("ci_upper", "CI upper", "num", 8),
        ],
        rows,
        notes: vec![
            format!("The null mean is {mu}; alternative: {alternative}; confidence level: {confidence}."),
            "Integer frequency weights are handled as replicated observations without expanding stored rows.".to_owned(),
        ],
    })], warnings))
}

const MAX_ANOVA_FACTOR_LEVELS: usize = 64;

fn run_twoway_anova(
    dataset: &Dataset,
    request: &MethodRequest,
    options_effective: &BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    let dependent_name = request
        .roles
        .get("dependent")
        .and_then(|values| values.first())
        .ok_or_else(|| {
            EngineError::InvalidRequest("required role dependent is missing".to_owned())
        })?;
    let factor_a_name = request
        .roles
        .get("factor_a")
        .and_then(|values| values.first())
        .ok_or_else(|| {
            EngineError::InvalidRequest("required role factor_a is missing".to_owned())
        })?;
    let factor_b_name = request
        .roles
        .get("factor_b")
        .and_then(|values| values.first())
        .ok_or_else(|| {
            EngineError::InvalidRequest("required role factor_b is missing".to_owned())
        })?;
    if dependent_name == factor_a_name
        || dependent_name == factor_b_name
        || factor_a_name == factor_b_name
    {
        return Err(EngineError::InvalidRequest(
            "dependent, factor_a, and factor_b must refer to different columns".to_owned(),
        ));
    }
    let dependent = dataset
        .column(dependent_name)
        .ok_or_else(|| EngineError::ColumnNotFound(dependent_name.clone()))?;
    let factor_a = dataset
        .column(factor_a_name)
        .ok_or_else(|| EngineError::ColumnNotFound(factor_a_name.clone()))?;
    let factor_b = dataset
        .column(factor_b_name)
        .ok_or_else(|| EngineError::ColumnNotFound(factor_b_name.clone()))?;
    for factor in [factor_a, factor_b] {
        if factor.measure() == stat_data::Measure::Scale {
            return Err(EngineError::InvalidRequest(format!(
                "column {} must be nominal or ordinal",
                factor.name()
            )));
        }
    }
    let na_action = match options_effective.get("na_action") {
        Some(MethodOptionValue::String(action)) if action == "fail" || action == "omit" => {
            action.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "na_action must be either fail or omit".to_owned(),
            ));
        }
    };
    let frequency_weights = dataset_frequency_weights(dataset, cancelled)?;
    let mut levels_a: Vec<Value> = Vec::new();
    let mut levels_b: Vec<Value> = Vec::new();
    let mut observations: Vec<(usize, usize, f64, u64)> = Vec::new();
    observations
        .try_reserve_exact(dataset.row_count())
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut missing_rows = 0usize;
    for row in 0..dataset.row_count() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let weight = match frequency_weights.as_deref() {
            Some(weights) => match weights[row] {
                Some(weight) => weight,
                None => {
                    missing_rows = missing_rows.saturating_add(1);
                    continue;
                }
            },
            None => 1,
        };
        if weight == 0 {
            continue;
        }
        let (Some(value), Some(a_value), Some(b_value)) = (
            numeric_value_at(dependent, row)?,
            category_at(factor_a, row),
            category_at(factor_b, row),
        ) else {
            missing_rows = missing_rows.saturating_add(1);
            continue;
        };
        let a_index = match levels_a
            .iter()
            .position(|level| category_cmp(level, &a_value).is_eq())
        {
            Some(index) => index,
            None => {
                if levels_a.len() >= MAX_ANOVA_FACTOR_LEVELS {
                    return Err(EngineError::InvalidRequest(format!(
                        "two-way ANOVA supports at most {MAX_ANOVA_FACTOR_LEVELS} levels for factor_a"
                    )));
                }
                levels_a
                    .try_reserve(1)
                    .map_err(|_| EngineError::AllocationFailed)?;
                levels_a.push(a_value);
                levels_a.len() - 1
            }
        };
        let b_index = match levels_b
            .iter()
            .position(|level| category_cmp(level, &b_value).is_eq())
        {
            Some(index) => index,
            None => {
                if levels_b.len() >= MAX_ANOVA_FACTOR_LEVELS {
                    return Err(EngineError::InvalidRequest(format!(
                        "two-way ANOVA supports at most {MAX_ANOVA_FACTOR_LEVELS} levels for factor_b"
                    )));
                }
                levels_b
                    .try_reserve(1)
                    .map_err(|_| EngineError::AllocationFailed)?;
                levels_b.push(b_value);
                levels_b.len() - 1
            }
        };
        observations.push((a_index, b_index, value, weight));
    }
    if na_action == "fail" && missing_rows > 0 {
        return Err(EngineError::InvalidRequest(format!(
            "column {dependent_name}, {factor_a_name}, or {factor_b_name} contains missing cases; use na_action=omit to exclude them"
        )));
    }
    if levels_a.len() < 2 || levels_b.len() < 2 {
        return Err(EngineError::InvalidRequest(
            "two-way ANOVA requires at least two observed levels for each factor".to_owned(),
        ));
    }
    let cell_count = levels_a
        .len()
        .checked_mul(levels_b.len())
        .ok_or(EngineError::AllocationFailed)?;
    let mut cells: Vec<Vec<(f64, u64)>> = Vec::new();
    cells
        .try_reserve_exact(cell_count)
        .map_err(|_| EngineError::AllocationFailed)?;
    cells.resize_with(cell_count, Vec::new);
    for (a_index, b_index, value, weight) in observations {
        let cell = &mut cells[a_index * levels_b.len() + b_index];
        cell.try_reserve(1)
            .map_err(|_| EngineError::AllocationFailed)?;
        cell.push((value, weight));
    }
    let mut effective_n = 0_u64;
    let mut cell_n = None;
    let mut cell_means = Vec::new();
    cell_means
        .try_reserve_exact(cell_count)
        .map_err(|_| EngineError::AllocationFailed)?;
    for (cell_index, cell) in cells.iter().enumerate() {
        check_cancelled(cancelled)?;
        let n = cell
            .iter()
            .try_fold(0_u64, |sum, (_, weight)| sum.checked_add(*weight))
            .filter(|n| *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
            .ok_or_else(|| {
                EngineError::InvalidRequest(
                    "effective two-way ANOVA sample size exceeds supported count".to_owned(),
                )
            })?;
        if n == 0 {
            return Err(EngineError::InvalidRequest(
                "two-way ANOVA requires every factor combination to contain observations"
                    .to_owned(),
            ));
        }
        if let Some(expected_n) = cell_n {
            if n != expected_n {
                return Err(EngineError::InvalidRequest(
                    "two-way ANOVA currently requires a balanced design with equal effective counts in every cell"
                        .to_owned(),
                ));
            }
        } else {
            cell_n = Some(n);
        }
        effective_n = effective_n
            .checked_add(n)
            .filter(|n| *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
            .ok_or_else(|| {
                EngineError::InvalidRequest(
                    "effective two-way ANOVA sample size exceeds supported count".to_owned(),
                )
            })?;
        let sum = cell
            .iter()
            .map(|(value, weight)| value * *weight as f64)
            .sum::<f64>();
        let mean = sum / n as f64;
        if !sum.is_finite() || !mean.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index: cell_index });
        }
        cell_means.push(mean);
    }
    let replicates_per_cell = cell_n.unwrap_or(0);
    if replicates_per_cell < 2 {
        return Err(EngineError::InvalidRequest(
            "two-way ANOVA requires at least two effective observations in every cell".to_owned(),
        ));
    }
    let factor_a_count = levels_a.len();
    let factor_b_count = levels_b.len();
    let mut means_a = vec![0.0; factor_a_count];
    let mut means_b = vec![0.0; factor_b_count];
    let mut grand_total = 0.0;
    for (a_index, mean_a) in means_a.iter_mut().enumerate() {
        for (b_index, mean_b) in means_b.iter_mut().enumerate() {
            let cell_index = a_index * factor_b_count + b_index;
            let cell_total = cell_means[cell_index] * replicates_per_cell as f64;
            *mean_a += cell_total;
            *mean_b += cell_total;
            grand_total += cell_total;
        }
    }
    for mean in &mut means_a {
        *mean /= (factor_b_count as u64 * replicates_per_cell) as f64;
    }
    for mean in &mut means_b {
        *mean /= (factor_a_count as u64 * replicates_per_cell) as f64;
    }
    let grand_mean = grand_total / effective_n as f64;
    if !grand_mean.is_finite()
        || means_a.iter().any(|mean| !mean.is_finite())
        || means_b.iter().any(|mean| !mean.is_finite())
    {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let mut ss_a = 0.0;
    let mut ss_b = 0.0;
    let mut ss_interaction = 0.0;
    let mut ss_error = 0.0;
    for mean_a in &means_a {
        ss_a += factor_b_count as f64 * replicates_per_cell as f64 * (*mean_a - grand_mean).powi(2);
    }
    for mean_b in &means_b {
        ss_b += factor_a_count as f64 * replicates_per_cell as f64 * (*mean_b - grand_mean).powi(2);
    }
    for (a_index, mean_a) in means_a.iter().enumerate() {
        for (b_index, mean_b) in means_b.iter().enumerate() {
            check_cancelled(cancelled)?;
            let cell_index = a_index * factor_b_count + b_index;
            let interaction = cell_means[cell_index] - *mean_a - *mean_b + grand_mean;
            ss_interaction += replicates_per_cell as f64 * interaction.powi(2);
            for (value, weight) in &cells[cell_index] {
                ss_error += *weight as f64 * (*value - cell_means[cell_index]).powi(2);
            }
        }
    }
    if !ss_a.is_finite()
        || !ss_b.is_finite()
        || !ss_interaction.is_finite()
        || !ss_error.is_finite()
    {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let ss_total = ss_a + ss_b + ss_interaction + ss_error;
    if !ss_total.is_finite() || ss_total <= 0.0 {
        return Err(EngineError::InvalidRequest(
            "two-way ANOVA is undefined when all response values are identical".to_owned(),
        ));
    }
    let df_a = factor_a_count - 1;
    let df_b = factor_b_count - 1;
    let df_interaction = df_a
        .checked_mul(df_b)
        .ok_or(EngineError::AllocationFailed)?;
    let df_error_u64 = effective_n - cell_count as u64;
    let df_error = usize::try_from(df_error_u64).map_err(|_| {
        EngineError::InvalidRequest(
            "two-way ANOVA residual degrees of freedom exceed the result-table range".to_owned(),
        )
    })?;
    let df_total = usize::try_from(effective_n - 1).map_err(|_| {
        EngineError::InvalidRequest(
            "two-way ANOVA degrees of freedom exceed the result-table range".to_owned(),
        )
    })?;
    let mse = ss_error / df_error_u64 as f64;
    let terms = [
        ("Factor A", df_a, ss_a),
        ("Factor B", df_b, ss_b),
        ("A × B", df_interaction, ss_interaction),
    ];
    let mut rows = Vec::new();
    rows.try_reserve_exact(5)
        .map_err(|_| EngineError::AllocationFailed)?;
    for (label, df, sum_squares) in terms {
        let mean_square = sum_squares / df as f64;
        let (f_statistic, p_value) = if mse > 0.0 {
            let statistic = mean_square / mse;
            if statistic.is_finite() {
                let x = df_error_u64 as f64 / (df_error_u64 as f64 + df as f64 * statistic);
                (
                    Some(statistic),
                    Some(
                        regularized_incomplete_beta(x, df_error_u64 as f64 * 0.5, df as f64 * 0.5)
                            .clamp(0.0, 1.0),
                    ),
                )
            } else {
                (None, Some(0.0))
            }
        } else if mean_square > 0.0 {
            (None, Some(0.0))
        } else {
            (None, None)
        };
        if !mean_square.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index: 0 });
        }
        rows.push(vec![
            TableCell::Text(label.to_owned()),
            TableCell::Integer(df),
            TableCell::Number(Some(sum_squares)),
            TableCell::Number(Some(mean_square)),
            TableCell::Number(f_statistic),
            TableCell::Number(p_value),
            TableCell::Number(Some(sum_squares / ss_total)),
        ]);
    }
    rows.push(vec![
        TableCell::Text("Error".to_owned()),
        TableCell::Integer(df_error),
        TableCell::Number(Some(ss_error)),
        TableCell::Number(Some(mse)),
        TableCell::Number(None),
        TableCell::Number(None),
        TableCell::Number(Some(ss_error / ss_total)),
    ]);
    rows.push(vec![
        TableCell::Text("Total".to_owned()),
        TableCell::Integer(df_total),
        TableCell::Number(Some(ss_total)),
        TableCell::Number(None),
        TableCell::Number(None),
        TableCell::Number(None),
        TableCell::Number(Some(1.0)),
    ]);
    let warnings = if missing_rows > 0 {
        vec![ResultWarning {
            code: "W_LISTWISE_DELETION".to_owned(),
            message_id: format!(
                "{missing_rows} baris dengan nilai hilang pada {dependent_name}, {factor_a_name}, atau {factor_b_name} dikeluarkan."
            ),
            message_en: format!(
                "{missing_rows} rows with missing values in {dependent_name}, {factor_a_name}, or {factor_b_name} were omitted."
            ),
        }]
    } else {
        Vec::new()
    };
    Ok((
        vec![ResultBlock::Table(TableBlock {
            id: "anova.twoway".to_owned(),
            title: "Two-Way Factorial Analysis of Variance".to_owned(),
            columns: vec![
                table_column("source", "Source", "text", 0),
                table_column("df", "df", "int", 0),
                table_column("sum_squares", "Sum of squares", "num", 8),
                table_column("mean_square", "Mean square", "num", 8),
                table_column("f_statistic", "F", "num", 8),
                table_column("p_value", "p-value", "p", 8),
                table_column("eta_squared", "Eta squared", "num", 8),
            ],
            rows,
            notes: vec![
                "Balanced complete factorial design; Type I, II, and III sums of squares coincide. Frequency weights are treated as replicated cases."
                    .to_owned(),
            ],
        })],
        warnings,
    ))
}

const MAX_ANOVA_GROUPS: usize = 64;

fn run_oneway_anova(
    dataset: &Dataset,
    request: &MethodRequest,
    options_effective: &BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    let dependent_name = request
        .roles
        .get("dependent")
        .and_then(|values| values.first())
        .ok_or_else(|| {
            EngineError::InvalidRequest("required role dependent is missing".to_owned())
        })?;
    let group_name = request
        .roles
        .get("group")
        .and_then(|values| values.first())
        .ok_or_else(|| EngineError::InvalidRequest("required role group is missing".to_owned()))?;
    if dependent_name == group_name {
        return Err(EngineError::InvalidRequest(
            "dependent and grouping variables must be different".to_owned(),
        ));
    }
    let dependent = dataset
        .column(dependent_name)
        .ok_or_else(|| EngineError::ColumnNotFound(dependent_name.clone()))?;
    let group_column = dataset
        .column(group_name)
        .ok_or_else(|| EngineError::ColumnNotFound(group_name.clone()))?;
    if group_column.measure() == stat_data::Measure::Scale {
        return Err(EngineError::InvalidRequest(format!(
            "column {} must be nominal or ordinal",
            group_column.name()
        )));
    }
    let na_action = match options_effective.get("na_action") {
        Some(MethodOptionValue::String(action)) if action == "fail" || action == "omit" => {
            action.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "na_action must be either fail or omit".to_owned(),
            ));
        }
    };

    let frequency_weights = dataset_frequency_weights(dataset, cancelled)?;
    let mut levels: Vec<Value> = Vec::new();
    let mut groups: Vec<Vec<(f64, u64)>> = Vec::new();
    let mut missing_rows = 0_usize;
    for row in 0..dataset.row_count() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let weight = match frequency_weights.as_deref() {
            Some(weights) => match weights[row] {
                Some(weight) => weight,
                None => {
                    missing_rows = missing_rows.saturating_add(1);
                    continue;
                }
            },
            None => 1,
        };
        if weight == 0 {
            continue;
        }
        let (Some(value), Some(group_value)) = (
            numeric_value_at(dependent, row)?,
            category_at(group_column, row),
        ) else {
            missing_rows = missing_rows.saturating_add(1);
            continue;
        };
        let group_index = match levels
            .iter()
            .position(|level| category_cmp(level, &group_value).is_eq())
        {
            Some(index) => index,
            None => {
                if levels.len() >= MAX_ANOVA_GROUPS {
                    return Err(EngineError::InvalidRequest(format!(
                        "one-way ANOVA supports at most {MAX_ANOVA_GROUPS} observed groups"
                    )));
                }
                levels
                    .try_reserve(1)
                    .map_err(|_| EngineError::AllocationFailed)?;
                groups
                    .try_reserve(1)
                    .map_err(|_| EngineError::AllocationFailed)?;
                levels.push(group_value);
                groups.push(Vec::new());
                levels.len() - 1
            }
        };
        groups[group_index]
            .try_reserve(1)
            .map_err(|_| EngineError::AllocationFailed)?;
        groups[group_index].push((value, weight));
    }
    if na_action == "fail" && missing_rows > 0 {
        return Err(EngineError::InvalidRequest(format!(
            "column {dependent_name} or grouping column {group_name} contains missing cases; use na_action=omit to exclude them"
        )));
    }
    if groups.len() < 2 {
        return Err(EngineError::InvalidRequest(
            "one-way ANOVA requires at least two observed groups".to_owned(),
        ));
    }

    let mut group_sizes = Vec::new();
    let mut group_means = Vec::new();
    group_sizes
        .try_reserve_exact(groups.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    group_means
        .try_reserve_exact(groups.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut effective_n = 0_u64;
    let mut weighted_total = 0.0;
    for (group_index, group) in groups.iter().enumerate() {
        check_cancelled(cancelled)?;
        let n = group
            .iter()
            .try_fold(0_u64, |sum, (_, weight)| sum.checked_add(*weight))
            .filter(|n| *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
            .ok_or_else(|| {
                EngineError::InvalidRequest(
                    "effective ANOVA sample size exceeds supported count".to_owned(),
                )
            })?;
        let sum = group
            .iter()
            .map(|(value, weight)| value * *weight as f64)
            .sum::<f64>();
        let mean = sum / n as f64;
        if n == 0 || !sum.is_finite() || !mean.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index: group_index });
        }
        effective_n = effective_n
            .checked_add(n)
            .filter(|n| *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
            .ok_or_else(|| {
                EngineError::InvalidRequest(
                    "effective ANOVA sample size exceeds supported count".to_owned(),
                )
            })?;
        weighted_total += sum;
        group_sizes.push(n);
        group_means.push(mean);
    }
    if effective_n <= groups.len() as u64 {
        return Err(EngineError::InvalidRequest(
            "one-way ANOVA requires positive within-group degrees of freedom".to_owned(),
        ));
    }
    let grand_mean = weighted_total / effective_n as f64;
    if !grand_mean.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let mut ss_between = 0.0;
    let mut ss_within = 0.0;
    for (group_index, group) in groups.iter().enumerate() {
        check_cancelled(cancelled)?;
        ss_between +=
            group_sizes[group_index] as f64 * (group_means[group_index] - grand_mean).powi(2);
        for (value, weight) in group {
            ss_within += *weight as f64 * (*value - group_means[group_index]).powi(2);
        }
    }
    if !ss_between.is_finite() || !ss_within.is_finite() || ss_between < 0.0 || ss_within < 0.0 {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let ss_total = ss_between + ss_within;
    if !ss_total.is_finite() || ss_total <= 0.0 {
        return Err(EngineError::InvalidRequest(
            "one-way ANOVA is undefined when all response values are identical".to_owned(),
        ));
    }
    let df_between = (groups.len() - 1) as f64;
    let df_within = (effective_n - groups.len() as u64) as f64;
    let ms_between = ss_between / df_between;
    let ms_within = ss_within / df_within;
    let (f_statistic, p_value) = if ms_within == 0.0 {
        (None, (ms_between > 0.0).then_some(0.0))
    } else {
        let statistic = ms_between / ms_within;
        if statistic.is_finite() {
            let x = df_within / (df_within + df_between * statistic);
            (
                Some(statistic),
                Some(
                    regularized_incomplete_beta(x, df_within * 0.5, df_between * 0.5)
                        .clamp(0.0, 1.0),
                ),
            )
        } else {
            (None, Some(0.0))
        }
    };
    let eta_squared = ss_between / ss_total;
    let n_rows = usize::try_from(effective_n).map_err(|_| {
        EngineError::InvalidRequest(
            "effective ANOVA sample size exceeds the result-table integer range".to_owned(),
        )
    })?;
    if !ms_between.is_finite() || !ms_within.is_finite() || !eta_squared.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let warnings = if missing_rows > 0 {
        vec![ResultWarning {
            code: "W_LISTWISE_DELETION".to_owned(),
            message_id: format!(
                "{missing_rows} baris dengan nilai hilang pada {dependent_name} atau {group_name} dikeluarkan."
            ),
            message_en: format!(
                "{missing_rows} rows with missing values in {dependent_name} or {group_name} were omitted."
            ),
        }]
    } else {
        Vec::new()
    };
    Ok((
        vec![ResultBlock::Table(TableBlock {
            id: "anova.oneway".to_owned(),
            title: "One-Way Analysis of Variance".to_owned(),
            columns: vec![
                table_column("groups", "Groups", "int", 0),
                table_column("n", "N", "int", 0),
                table_column("missing", "Missing", "int", 0),
                table_column("df_between", "Between df", "num", 0),
                table_column("df_within", "Within df", "num", 0),
                table_column("ss_between", "Between SS", "num", 8),
                table_column("ss_within", "Within SS", "num", 8),
                table_column("ss_total", "Total SS", "num", 8),
                table_column("ms_between", "Between MS", "num", 8),
                table_column("ms_within", "Within MS", "num", 8),
                table_column("f_statistic", "F", "num", 8),
                table_column("p_value", "p-value", "p", 8),
                table_column("eta_squared", "Eta squared", "num", 8),
            ],
            rows: vec![vec![
                TableCell::Integer(groups.len()),
                TableCell::Integer(n_rows),
                TableCell::Integer(missing_rows),
                TableCell::Number(Some(df_between)),
                TableCell::Number(Some(df_within)),
                TableCell::Number(Some(ss_between)),
                TableCell::Number(Some(ss_within)),
                TableCell::Number(Some(ss_total)),
                TableCell::Number(Some(ms_between)),
                TableCell::Number(Some(ms_within)),
                TableCell::Number(f_statistic),
                TableCell::Number(p_value),
                TableCell::Number(Some(eta_squared)),
            ]],
            notes: vec![
                "Classical fixed-effects one-way ANOVA; integer frequency weights are treated as replicated cases without row expansion."
                    .to_owned(),
            ],
        })],
        warnings,
    ))
}

fn run_bartlett(
    dataset: &Dataset,
    request: &MethodRequest,
    options_effective: &BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    let dependent_name = request
        .roles
        .get("dependent")
        .and_then(|values| values.first())
        .ok_or_else(|| {
            EngineError::InvalidRequest("required role dependent is missing".to_owned())
        })?;
    let group_name = request
        .roles
        .get("group")
        .and_then(|values| values.first())
        .ok_or_else(|| EngineError::InvalidRequest("required role group is missing".to_owned()))?;
    let dependent = dataset
        .column(dependent_name)
        .ok_or_else(|| EngineError::ColumnNotFound(dependent_name.clone()))?;
    let group_column = dataset
        .column(group_name)
        .ok_or_else(|| EngineError::ColumnNotFound(group_name.clone()))?;
    if dependent_name == group_name {
        return Err(EngineError::InvalidRequest(
            "dependent and grouping variables must be different".to_owned(),
        ));
    }
    if group_column.measure() == stat_data::Measure::Scale {
        return Err(EngineError::InvalidRequest(format!(
            "column {} must be nominal or ordinal",
            group_column.name()
        )));
    }
    let na_action = match options_effective.get("na_action") {
        Some(MethodOptionValue::String(action)) if action == "fail" || action == "omit" => {
            action.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "na_action must be either fail or omit".to_owned(),
            ))
        }
    };
    let frequency_weights = dataset_frequency_weights(dataset, cancelled)?;
    let mut levels: Vec<Value> = Vec::new();
    let mut groups: Vec<Vec<(f64, u64)>> = Vec::new();
    let mut missing_rows = 0usize;
    for row in 0..dataset.row_count() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let weight = match frequency_weights.as_deref() {
            Some(weights) => match weights[row] {
                Some(weight) => weight,
                None => {
                    missing_rows = missing_rows.saturating_add(1);
                    continue;
                }
            },
            None => 1,
        };
        if weight == 0 {
            continue;
        }
        let (Some(value), Some(group_value)) = (
            numeric_value_at(dependent, row)?,
            category_at(group_column, row),
        ) else {
            missing_rows = missing_rows.saturating_add(1);
            continue;
        };
        let group_index = match levels
            .iter()
            .position(|level| category_cmp(level, &group_value).is_eq())
        {
            Some(index) => index,
            None => {
                if levels.len() >= MAX_LEVENE_GROUPS {
                    return Err(EngineError::InvalidRequest(format!(
                        "Bartlett supports at most {MAX_LEVENE_GROUPS} observed groups"
                    )));
                }
                levels
                    .try_reserve(1)
                    .map_err(|_| EngineError::AllocationFailed)?;
                groups
                    .try_reserve(1)
                    .map_err(|_| EngineError::AllocationFailed)?;
                levels.push(group_value);
                groups.push(Vec::new());
                levels.len() - 1
            }
        };
        groups[group_index]
            .try_reserve(1)
            .map_err(|_| EngineError::AllocationFailed)?;
        groups[group_index].push((value, weight));
    }
    if na_action == "fail" && missing_rows > 0 {
        return Err(EngineError::InvalidRequest(format!(
            "column {dependent_name} or grouping column {group_name} contains missing cases; use na_action=omit to exclude them"
        )));
    }
    if groups.len() < 2 {
        return Err(EngineError::InvalidRequest(format!(
            "Bartlett requires at least two observed groups for {dependent_name}"
        )));
    }

    let mut effective_n = 0u64;
    let mut group_sizes = Vec::new();
    let mut group_variances = Vec::new();
    group_sizes
        .try_reserve_exact(groups.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    group_variances
        .try_reserve_exact(groups.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    for (index, group) in groups.iter().enumerate() {
        let n = group
            .iter()
            .try_fold(0_u64, |sum, (_, weight)| sum.checked_add(*weight))
            .filter(|n| *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
            .ok_or_else(|| {
                EngineError::InvalidRequest(
                    "effective Bartlett sample size exceeds supported count".to_owned(),
                )
            })?;
        if n < 2 {
            return Err(EngineError::InvalidRequest(format!(
                "Bartlett requires at least two effective observations in every group; group {} has {n}",
                index + 1
            )));
        }
        effective_n = effective_n
            .checked_add(n)
            .filter(|n| *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
            .ok_or_else(|| {
                EngineError::InvalidRequest(
                    "effective Bartlett sample size exceeds supported count".to_owned(),
                )
            })?;
        let mean = group
            .iter()
            .map(|(value, weight)| value * *weight as f64)
            .sum::<f64>()
            / n as f64;
        if !mean.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index });
        }
        let sum_squares = group
            .iter()
            .map(|(value, weight)| *weight as f64 * (*value - mean).powi(2))
            .sum::<f64>();
        let variance = sum_squares / (n - 1) as f64;
        if !variance.is_finite() || variance <= 0.0 {
            return Err(EngineError::InvalidRequest(format!(
                "Bartlett requires a positive finite sample variance in every group; group {} is constant or numerically degenerate",
                index + 1
            )));
        }
        group_sizes.push(n);
        group_variances.push(variance);
    }
    if effective_n <= groups.len() as u64 {
        return Err(EngineError::InvalidRequest(
            "Bartlett requires positive residual degrees of freedom".to_owned(),
        ));
    }
    let residual_df = effective_n - groups.len() as u64;
    let pooled_variance = group_sizes
        .iter()
        .zip(&group_variances)
        .map(|(n, variance)| (*n - 1) as f64 * variance)
        .sum::<f64>()
        / residual_df as f64;
    if !pooled_variance.is_finite() || pooled_variance <= 0.0 {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let sum_inverse_df = group_sizes
        .iter()
        .map(|n| 1.0 / (*n - 1) as f64)
        .sum::<f64>();
    let k = groups.len() as f64;
    let correction = 1.0 + (sum_inverse_df - 1.0 / residual_df as f64) / (3.0 * (k - 1.0));
    let raw_statistic = (residual_df as f64 * pooled_variance.ln()
        - group_sizes
            .iter()
            .zip(&group_variances)
            .map(|(n, variance)| (*n - 1) as f64 * variance.ln())
            .sum::<f64>())
        / correction;
    if !raw_statistic.is_finite() || !correction.is_finite() || correction <= 0.0 {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    let statistic = raw_statistic.max(0.0);
    let df = groups.len() - 1;
    let p_value = gamma_q(df as f64 * 0.5, statistic * 0.5)
        .ok_or(EngineError::NonFiniteIntermediate { index: 0 })?
        .clamp(0.0, 1.0);
    let mut warnings = Vec::new();
    if missing_rows > 0 {
        warnings.push(ResultWarning {
            code: "W_LISTWISE_DELETION".to_owned(),
            message_id: format!("{missing_rows} baris dengan nilai hilang pada {dependent_name} atau {group_name} dikeluarkan."),
            message_en: format!("{missing_rows} rows with missing values in {dependent_name} or {group_name} were omitted."),
        });
    }
    Ok((vec![ResultBlock::Table(TableBlock {
        id: "assumptions.bartlett".to_owned(),
        title: "Bartlett's test of equality of variances".to_owned(),
        columns: vec![
            table_column("variable", "Variable", "text", 0),
            table_column("groups", "Groups", "int", 0),
            table_column("n", "N", "int", 0),
            table_column("missing", "Missing", "int", 0),
            table_column("statistic", "Chi-square", "num", 8),
            table_column("df", "df", "int", 0),
            table_column("p_value", "p-value", "p", 8),
        ],
        rows: vec![vec![
            TableCell::Text(dependent_name.clone()),
            TableCell::Integer(groups.len()),
            TableCell::Number(Some(effective_n as f64)),
            TableCell::Integer(missing_rows),
            TableCell::Number(Some(statistic)),
            TableCell::Integer(df),
            TableCell::Number(Some(p_value)),
        ]],
        notes: vec![
            "The small-sample corrected Bartlett statistic is compared with a chi-square distribution under normality.".to_owned(),
            "Bartlett's test is sensitive to departures from within-group normality; consider the median-centered Levene test for greater robustness.".to_owned(),
            "Integer frequency weights are handled as replicated observations without expanding stored rows.".to_owned(),
        ],
    })], warnings))
}

const MAX_LEVENE_GROUPS: usize = 64;

fn run_levene(
    dataset: &Dataset,
    request: &MethodRequest,
    options_effective: &BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    let variables = request.roles.get("variables").ok_or_else(|| {
        EngineError::InvalidRequest("required role variables is missing".to_owned())
    })?;
    let group_name = request
        .roles
        .get("groups")
        .and_then(|values| values.first())
        .ok_or_else(|| EngineError::InvalidRequest("required role groups is missing".to_owned()))?;
    let group_column = dataset
        .column(group_name)
        .ok_or_else(|| EngineError::ColumnNotFound(group_name.clone()))?;
    if group_column.measure() == stat_data::Measure::Scale {
        return Err(EngineError::InvalidRequest(format!(
            "column {} must be nominal or ordinal",
            group_column.name()
        )));
    }
    let center = match options_effective.get("center") {
        Some(MethodOptionValue::String(center)) if center == "mean" || center == "median" => {
            center.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "center must be either median or mean".into(),
            ))
        }
    };
    let na_action = match options_effective.get("na_action") {
        Some(MethodOptionValue::String(action)) if action == "fail" || action == "omit" => {
            action.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "na_action must be either fail or omit".into(),
            ))
        }
    };
    let frequency_weights = dataset_frequency_weights(dataset, cancelled)?;
    let mut output_rows = Vec::new();
    output_rows
        .try_reserve_exact(variables.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut warnings = Vec::new();

    for variable_name in variables {
        check_cancelled(cancelled)?;
        if variable_name == group_name {
            return Err(EngineError::InvalidRequest(
                "the measured variable and grouping variable must be different".to_owned(),
            ));
        }
        let column = dataset
            .column(variable_name)
            .ok_or_else(|| EngineError::ColumnNotFound(variable_name.clone()))?;
        let mut levels: Vec<Value> = Vec::new();
        let mut groups: Vec<Vec<(f64, u64)>> = Vec::new();
        let mut missing_rows = 0usize;
        for row in 0..dataset.row_count() {
            if row & 1023 == 0 {
                check_cancelled(cancelled)?;
            }
            let weight = match frequency_weights.as_deref() {
                Some(weights) => match weights[row] {
                    Some(weight) => weight,
                    None => {
                        missing_rows = missing_rows.saturating_add(1);
                        continue;
                    }
                },
                None => 1,
            };
            if weight == 0 {
                continue;
            }
            let (Some(value), Some(group_value)) = (
                numeric_value_at(column, row)?,
                category_at(group_column, row),
            ) else {
                missing_rows = missing_rows.saturating_add(1);
                continue;
            };
            let group_index = match levels
                .iter()
                .position(|level| category_cmp(level, &group_value).is_eq())
            {
                Some(index) => index,
                None => {
                    if levels.len() >= MAX_LEVENE_GROUPS {
                        return Err(EngineError::InvalidRequest(format!(
                            "Levene supports at most {MAX_LEVENE_GROUPS} observed groups"
                        )));
                    }
                    levels
                        .try_reserve(1)
                        .map_err(|_| EngineError::AllocationFailed)?;
                    groups
                        .try_reserve(1)
                        .map_err(|_| EngineError::AllocationFailed)?;
                    levels.push(group_value);
                    groups.push(Vec::new());
                    levels.len() - 1
                }
            };
            groups[group_index]
                .try_reserve(1)
                .map_err(|_| EngineError::AllocationFailed)?;
            groups[group_index].push((value, weight));
        }
        if na_action == "fail" && missing_rows > 0 {
            return Err(EngineError::InvalidRequest(format!(
                "column {variable_name} or grouping column {group_name} contains missing cases; use na_action=omit to exclude them"
            )));
        }
        if levels.len() < 2 {
            return Err(EngineError::InvalidRequest(format!(
                "Levene requires at least two observed groups for {variable_name}"
            )));
        }

        let mut group_sizes = Vec::new();
        let mut group_centers = Vec::new();
        group_sizes
            .try_reserve_exact(groups.len())
            .map_err(|_| EngineError::AllocationFailed)?;
        group_centers
            .try_reserve_exact(groups.len())
            .map_err(|_| EngineError::AllocationFailed)?;
        let mut effective_n = 0u64;
        for group in &mut groups {
            if group.is_empty() {
                return Err(EngineError::InvalidRequest(
                    "observed group has no usable data".into(),
                ));
            }
            let n = group
                .iter()
                .try_fold(0_u64, |sum, (_, weight)| sum.checked_add(*weight))
                .filter(|n| *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
                .ok_or_else(|| {
                    EngineError::InvalidRequest(
                        "effective Levene sample size exceeds supported count".into(),
                    )
                })?;
            effective_n = effective_n
                .checked_add(n)
                .filter(|n| *n <= MAX_FREQUENCY_WEIGHT_TOTAL)
                .ok_or_else(|| {
                    EngineError::InvalidRequest(
                        "effective Levene sample size exceeds supported count".into(),
                    )
                })?;
            let center_value = if center == "mean" {
                group
                    .iter()
                    .map(|(value, weight)| value * *weight as f64)
                    .sum::<f64>()
                    / n as f64
            } else {
                weighted_median(group)?
            };
            if !center_value.is_finite() {
                return Err(EngineError::NonFiniteIntermediate { index: 0 });
            }
            group_sizes.push(n);
            group_centers.push(center_value);
        }
        if effective_n <= groups.len() as u64 || group_sizes.contains(&0) {
            return Err(EngineError::InvalidRequest(
                "Levene requires positive residual degrees of freedom".to_owned(),
            ));
        }

        let mut group_deviation_means = Vec::new();
        let mut group_deviations = Vec::new();
        group_deviation_means
            .try_reserve_exact(groups.len())
            .map_err(|_| EngineError::AllocationFailed)?;
        group_deviations
            .try_reserve_exact(groups.len())
            .map_err(|_| EngineError::AllocationFailed)?;
        let mut weighted_deviation_total = 0.0;
        for (group_index, group) in groups.iter().enumerate() {
            let mut deviations = Vec::new();
            deviations
                .try_reserve_exact(group.len())
                .map_err(|_| EngineError::AllocationFailed)?;
            let mut sum = 0.0;
            for (value, weight) in group {
                let deviation = (value - group_centers[group_index]).abs();
                sum += deviation * *weight as f64;
                deviations.push((deviation, *weight));
            }
            let mean = sum / group_sizes[group_index] as f64;
            if !mean.is_finite() {
                return Err(EngineError::NonFiniteIntermediate { index: group_index });
            }
            weighted_deviation_total += sum;
            group_deviation_means.push(mean);
            group_deviations.push(deviations);
        }
        let grand_mean = weighted_deviation_total / effective_n as f64;
        let mut between = 0.0;
        let mut within = 0.0;
        for group_index in 0..groups.len() {
            let n = group_sizes[group_index] as f64;
            between += n * (group_deviation_means[group_index] - grand_mean).powi(2);
            for (deviation, weight) in &group_deviations[group_index] {
                within += *weight as f64 * (deviation - group_deviation_means[group_index]).powi(2);
            }
        }
        let df1 = (groups.len() - 1) as f64;
        let df2 = (effective_n - groups.len() as u64) as f64;
        let numerator = between / df1;
        let denominator = within / df2;
        let (statistic, p_value) = if denominator == 0.0 {
            (None, (numerator > 0.0).then_some(0.0))
        } else {
            let value = numerator / denominator;
            if value.is_finite() {
                let statistic = value.max(0.0);
                let x = df2 / (df2 + df1 * statistic);
                (
                    Some(statistic),
                    Some(regularized_incomplete_beta(x, df2 * 0.5, df1 * 0.5).clamp(0.0, 1.0)),
                )
            } else {
                (None, Some(0.0))
            }
        };
        output_rows.push(vec![
            TableCell::Text(variable_name.clone()),
            TableCell::Integer(groups.len()),
            TableCell::Number(Some(effective_n as f64)),
            TableCell::Integer(missing_rows),
            TableCell::Number(statistic),
            TableCell::Number(Some(df1)),
            TableCell::Number(Some(df2)),
            TableCell::Number(p_value),
        ]);
        if missing_rows > 0 {
            warnings.push(ResultWarning {
                code: "W_LISTWISE_DELETION".to_owned(),
                message_id: format!("{missing_rows} baris dengan nilai hilang pada {variable_name} atau {group_name} dikeluarkan."),
                message_en: format!("{missing_rows} rows with missing values in {variable_name} or {group_name} were omitted."),
            });
        }
    }

    Ok((vec![ResultBlock::Table(TableBlock {
        id: "assumptions.levene".to_owned(),
        title: "Levene's test of equality of variances".to_owned(),
        columns: vec![
            table_column("variable", "Variable", "text", 0),
            table_column("groups", "Groups", "int", 0),
            table_column("n", "N", "int", 0),
            table_column("missing", "Missing", "int", 0),
            table_column("statistic", "F", "num", 8),
            table_column("df1", "df1", "num", 0),
            table_column("df2", "df2", "num", 0),
            table_column("p_value", "p-value", "p", 8),
        ],
        rows: output_rows,
        notes: vec![
            format!("Absolute deviations are centered on each group {center}; the test uses a one-way ANOVA of those deviations."),
            "When the within-group deviation sum of squares is zero, F is undefined; p is zero only when between-group deviation means differ, and otherwise is undefined.".to_owned(),
            "Integer frequency weights are handled as replicated cases without expanding the input rows.".to_owned(),
        ],
    })], warnings))
}

fn weighted_median(values: &mut [(f64, u64)]) -> Result<f64, EngineError> {
    values.sort_by(|a, b| a.0.total_cmp(&b.0));
    let total = values
        .iter()
        .try_fold(0_u64, |sum, (_, weight)| sum.checked_add(*weight))
        .ok_or_else(|| EngineError::InvalidRequest("weighted median count overflow".to_owned()))?;
    if total == 0 {
        return Err(EngineError::EmptySample);
    }
    let lower = weighted_order_statistic(values, (total - 1) / 2)?;
    let upper = weighted_order_statistic(values, total / 2)?;
    Ok(lower * 0.5 + upper * 0.5)
}

fn weighted_order_statistic(values: &[(f64, u64)], index: u64) -> Result<f64, EngineError> {
    let mut cumulative = 0_u64;
    for (value, weight) in values {
        cumulative = cumulative.checked_add(*weight).ok_or_else(|| {
            EngineError::InvalidRequest("weighted median count overflow".to_owned())
        })?;
        if index < cumulative {
            return Ok(*value);
        }
    }
    Err(EngineError::InvalidRequest(
        "weighted median order statistic is out of range".to_owned(),
    ))
}

const MAX_SHAPIRO_OBSERVATIONS: usize = 5_000;

fn run_shapiro_wilk(
    dataset: &Dataset,
    request: &MethodRequest,
    options_effective: &BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    let variables = request.roles.get("variables").ok_or_else(|| {
        EngineError::InvalidRequest("required role variables is missing".to_owned())
    })?;
    let na_action = match options_effective.get("na_action") {
        Some(MethodOptionValue::String(action)) if action == "fail" || action == "omit" => {
            action.as_str()
        }
        _ => {
            return Err(EngineError::InvalidRequest(
                "na_action must be either fail or omit".to_owned(),
            ))
        }
    };
    let frequency_weights = dataset_frequency_weights(dataset, cancelled)?;
    let mut rows = Vec::new();
    rows.try_reserve_exact(variables.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut warnings = Vec::new();
    for name in variables {
        check_cancelled(cancelled)?;
        let column = dataset
            .column(name)
            .ok_or_else(|| EngineError::ColumnNotFound(name.clone()))?;
        let mut values = Vec::new();
        values
            .try_reserve_exact(MAX_SHAPIRO_OBSERVATIONS)
            .map_err(|_| EngineError::AllocationFailed)?;
        let mut missing = 0usize;
        for row in 0..column.data().len() {
            if row & 1023 == 0 {
                check_cancelled(cancelled)?;
            }
            let weight = match frequency_weights.as_deref() {
                Some(weights) => match weights[row] {
                    Some(weight) => weight,
                    None => {
                        missing = missing.saturating_add(1);
                        continue;
                    }
                },
                None => 1,
            };
            if weight == 0 {
                continue;
            }
            let Some(value) = numeric_value_at(column, row)? else {
                missing = missing.saturating_add(1);
                continue;
            };
            if weight > (MAX_SHAPIRO_OBSERVATIONS - values.len()) as u64 {
                return Err(EngineError::InvalidRequest(format!(
                    "Shapiro-Wilk supports at most {MAX_SHAPIRO_OBSERVATIONS} effective observations per variable"
                )));
            }
            values.extend(std::iter::repeat_n(value, weight as usize));
        }
        if na_action == "fail" && missing > 0 {
            return Err(EngineError::InvalidRequest(format!(
                "column {name} contains {missing} missing cases; use na_action=omit to exclude them"
            )));
        }
        if values.len() < 3 {
            return Err(EngineError::InvalidRequest(format!(
                "Shapiro-Wilk requires at least 3 effective observations for {name}"
            )));
        }
        sort_f64_cancellable(&mut values, cancelled)?;
        let (statistic, p_value) = shapiro_wilk_statistic(&values, cancelled)?;
        rows.push(vec![
            TableCell::Text(name.clone()),
            TableCell::Integer(values.len()),
            TableCell::Integer(missing),
            TableCell::Number(Some(statistic)),
            TableCell::Number(Some(p_value)),
        ]);
        if missing > 0 {
            warnings.push(ResultWarning {
                code: "W_LISTWISE_DELETION".to_owned(),
                message_id: format!("{missing} baris dengan nilai hilang pada {name} dikeluarkan."),
                message_en: format!("{missing} rows with missing values in {name} were omitted."),
            });
        }
    }
    check_cancelled(cancelled)?;
    Ok((vec![ResultBlock::Table(TableBlock {
        id: "assumptions.shapiro_wilk".to_owned(),
        title: "Shapiro-Wilk normality test".to_owned(),
        columns: vec![
            table_column("variable", "Variable", "text", 0),
            table_column("n", "N", "int", 0),
            table_column("missing", "Missing", "int", 0),
            table_column("statistic", "W", "num", 10),
            table_column("p_value", "p-value", "p", 10),
        ],
        rows,
        notes: vec![
            "W coefficients and finite-sample p-values use Royston's AS R94 approximation; p-values are approximate, not exact.".to_owned(),
            "Effective sample size must be between 3 and 5,000. Integer frequency weights are treated as replicated cases within that bound.".to_owned(),
        ],
    })], warnings))
}

fn shapiro_wilk_statistic(
    sorted: &[f64],
    cancelled: Option<&AtomicBool>,
) -> Result<(f64, f64), EngineError> {
    let n = sorted.len();
    if !(3..=MAX_SHAPIRO_OBSERVATIONS).contains(&n) {
        return Err(EngineError::InvalidRequest(format!(
            "Shapiro-Wilk requires 3 through {MAX_SHAPIRO_OBSERVATIONS} observations"
        )));
    }
    let scale = sorted
        .iter()
        .map(|value| value.abs())
        .fold(0.0_f64, f64::max);
    if scale == 0.0 {
        return Err(EngineError::InvalidRequest(
            "Shapiro-Wilk is undefined for a constant sample".to_owned(),
        ));
    }
    let scaled = sorted
        .iter()
        .map(|value| *value / scale)
        .collect::<Vec<_>>();
    let mut mean = 0.0;
    for (index, value) in scaled.iter().enumerate() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        mean += (*value - mean) / (index + 1) as f64;
    }
    let sum_squares = scaled
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f64>();
    if !sum_squares.is_finite() || sum_squares <= 0.0 {
        return Err(EngineError::InvalidRequest(
            "Shapiro-Wilk is undefined for a constant sample".to_owned(),
        ));
    }
    let half = n / 2;
    let mut coefficients = Vec::new();
    coefficients
        .try_reserve_exact(half)
        .map_err(|_| EngineError::AllocationFailed)?;
    if n == 3 {
        coefficients.push(std::f64::consts::FRAC_1_SQRT_2);
    } else {
        let mut expected = Vec::new();
        expected
            .try_reserve_exact(half)
            .map_err(|_| EngineError::AllocationFailed)?;
        let mut expected_squares = 0.0;
        for i in 1..=half {
            let probability = (i as f64 - 0.375) / (n as f64 + 0.25);
            let value = inverse_standard_normal(probability);
            expected_squares += 2.0 * value * value;
            expected.push(value);
        }
        let expected_norm = expected_squares.sqrt();
        let reciprocal_sqrt_n = 1.0 / (n as f64).sqrt();
        let a1 = polynomial(
            &[0.0, 0.221157, -0.147981, -2.071190, 4.434685, -2.706056],
            reciprocal_sqrt_n,
        ) - expected[0] / expected_norm;
        coefficients.push(a1);
        if n > 5 {
            let a2 = polynomial(
                &[0.0, 0.042981, -0.293762, -1.752461, 5.682633, -3.582633],
                reciprocal_sqrt_n,
            ) - expected[1] / expected_norm;
            let factor = ((1.0 - 2.0 * (a1.powi(2) + a2.powi(2)))
                / (expected_squares - 2.0 * (expected[0].powi(2) + expected[1].powi(2))))
            .sqrt();
            coefficients.push(a2);
            coefficients.extend(expected[2..].iter().map(|value| -value * factor));
        } else {
            let factor =
                ((1.0 - 2.0 * a1.powi(2)) / (expected_squares - 2.0 * expected[0].powi(2))).sqrt();
            coefficients.extend(expected[1..].iter().map(|value| -value * factor));
        }
    }
    let mut numerator = 0.0;
    for (i, coefficient) in coefficients.iter().enumerate() {
        numerator += coefficient * (scaled[n - 1 - i] - scaled[i]);
    }
    let w = (numerator * numerator / sum_squares).clamp(0.0, 1.0);
    let p = shapiro_wilk_p_value(w, n)?;
    if !w.is_finite() || !p.is_finite() {
        return Err(EngineError::NonFiniteIntermediate { index: 0 });
    }
    Ok((w, p.clamp(0.0, 1.0)))
}

fn polynomial(coefficients: &[f64], x: f64) -> f64 {
    coefficients
        .iter()
        .rev()
        .fold(0.0, |value, coefficient| value * x + coefficient)
}

fn shapiro_wilk_p_value(w: f64, n: usize) -> Result<f64, EngineError> {
    if n == 3 {
        let p = (6.0 / std::f64::consts::PI) * (w.sqrt().asin() - (0.75_f64).sqrt().asin());
        return Ok(p.clamp(0.0, 1.0));
    }
    let mut y = (1.0 - w).ln();
    let (mean, standard_deviation) = if n <= 11 {
        let gamma = -2.273 + 0.459 * n as f64;
        if y >= gamma {
            return Ok(0.0);
        }
        y = -(gamma - y).ln();
        let n = n as f64;
        let mean = polynomial(&[0.5440, -0.39978, 0.025054, -0.0006714], n);
        let log_sd = polynomial(&[1.3822, -0.77857, 0.062767, -0.0020322], n);
        (mean, log_sd.exp())
    } else {
        let log_n = (n as f64).ln();
        let mean = polynomial(&[-1.5861, -0.31082, -0.083751, 0.0038915], log_n);
        let log_sd = polynomial(&[-0.4803, -0.082676, 0.0030302], log_n);
        (mean, log_sd.exp())
    };
    let z = (y - mean) / standard_deviation;
    standard_normal_survival(z)
}

fn standard_normal_survival(z: f64) -> Result<f64, EngineError> {
    if z.abs() >= 38.0 {
        return Ok(if z > 0.0 { 0.0 } else { 1.0 });
    }
    let tail = gamma_q(0.5, z * z / 2.0)
        .filter(|value| value.is_finite())
        .ok_or(EngineError::NonFiniteIntermediate { index: 0 })?
        * 0.5;
    Ok(if z >= 0.0 { tail } else { 1.0 - tail })
}

fn run_ols(
    dataset: &Dataset,
    request: &MethodRequest,
    options_effective: &BTreeMap<String, MethodOptionValue>,
    cancelled: Option<&AtomicBool>,
) -> Result<(Vec<ResultBlock>, Vec<ResultWarning>), EngineError> {
    check_cancelled(cancelled)?;
    let dependent_name = request
        .roles
        .get("dependent")
        .and_then(|values| values.first())
        .ok_or_else(|| EngineError::InvalidRequest("dependent role is missing".to_owned()))?;
    let predictor_names = request
        .roles
        .get("predictors")
        .ok_or_else(|| EngineError::InvalidRequest("predictors role is missing".to_owned()))?;
    let dependent = dataset
        .column(dependent_name)
        .ok_or_else(|| EngineError::ColumnNotFound(dependent_name.clone()))?;
    let mut predictors = Vec::new();
    predictors
        .try_reserve_exact(predictor_names.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    for name in predictor_names {
        check_cancelled(cancelled)?;
        let column = dataset
            .column(name)
            .ok_or_else(|| EngineError::ColumnNotFound(name.clone()))?;
        predictors.push((name.as_str(), column));
    }
    let include_intercept = match options_effective.get("include_intercept") {
        Some(MethodOptionValue::Boolean(value)) => *value,
        _ => true,
    };
    let frequency_weights = dataset_frequency_weights(dataset, cancelled)?;
    let design_len = dataset
        .row_count()
        .checked_mul(predictors.len())
        .ok_or(EngineError::AllocationFailed)?;
    let mut design_values = Vec::new();
    design_values
        .try_reserve_exact(design_len)
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut response_values = Vec::new();
    response_values
        .try_reserve_exact(dataset.row_count())
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut row_values = Vec::new();
    row_values
        .try_reserve_exact(predictors.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    let mut fit_weights = frequency_weights.as_ref().map(|_| Vec::new());
    if let Some(weights) = &mut fit_weights {
        weights
            .try_reserve_exact(dataset.row_count())
            .map_err(|_| EngineError::AllocationFailed)?;
    }
    let mut dropped_rows = 0usize;

    for row in 0..dataset.row_count() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let row_weight = frequency_weights.as_ref().map(|weights| weights[row]);
        if matches!(row_weight, Some(None)) {
            dropped_rows += 1;
            continue;
        }
        if matches!(row_weight, Some(Some(0))) {
            continue;
        }
        let response = numeric_value_at(dependent, row)?;
        row_values.clear();
        let mut complete = response.is_some();
        for (predictor_index, (_, column)) in predictors.iter().enumerate() {
            if predictor_index & 1023 == 0 {
                check_cancelled(cancelled)?;
            }
            match numeric_value_at(column, row)? {
                Some(value) => row_values.push(value),
                None => complete = false,
            }
        }
        if !complete {
            dropped_rows += 1;
            continue;
        }
        response_values.push(response.ok_or(EngineError::EmptySample)?);
        design_values.extend_from_slice(&row_values);
        if let (Some(weights), Some(fit_weights)) = (&frequency_weights, &mut fit_weights) {
            fit_weights.push(Some(weights[row].ok_or(EngineError::EmptySample)?));
        }
    }
    if response_values.is_empty() {
        return Err(EngineError::EmptySample);
    }
    let predictors_matrix = Matrix::new(response_values.len(), predictors.len(), design_values)?;
    let fit = match (&fit_weights, cancelled) {
        (Some(weights), Some(flag)) => fit_frequency_weighted_ols_cancellable(
            &predictors_matrix,
            &response_values,
            weights,
            include_intercept,
            flag,
        )?,
        (Some(weights), None) => fit_frequency_weighted_ols(
            &predictors_matrix,
            &response_values,
            weights,
            include_intercept,
        )?,
        (None, Some(flag)) => fit_ols_cancellable(
            &predictors_matrix,
            &response_values,
            include_intercept,
            flag,
        )?,
        (None, None) => fit_ols(&predictors_matrix, &response_values, include_intercept)?,
    };

    let mut coefficient_rows = Vec::new();
    coefficient_rows
        .try_reserve_exact(fit.coefficients.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    for (index, (coefficient, standard_error)) in fit
        .coefficients
        .iter()
        .zip(&fit.coefficient_standard_errors)
        .enumerate()
    {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let term = if include_intercept && index == 0 {
            "(Intercept)".to_owned()
        } else {
            let predictor_index = index - if include_intercept { 1 } else { 0 };
            predictors[predictor_index].0.to_owned()
        };
        coefficient_rows.push(vec![
            TableCell::Text(term),
            TableCell::Number(Some(*coefficient)),
            TableCell::Number(Some(*standard_error)),
        ]);
    }

    let fit_rows = vec![
        vec![
            TableCell::Text("Observations".to_owned()),
            TableCell::Integer(fit.nobs),
        ],
        vec![
            TableCell::Text("Residual degrees of freedom".to_owned()),
            TableCell::Integer(fit.df_residual),
        ],
        vec![
            TableCell::Text("SSE".to_owned()),
            TableCell::Number(Some(fit.sse)),
        ],
        vec![
            TableCell::Text("TSS".to_owned()),
            TableCell::Number(Some(fit.tss)),
        ],
        vec![
            TableCell::Text("R squared".to_owned()),
            TableCell::Number(fit.r_squared),
        ],
        vec![
            TableCell::Text("Adjusted R squared".to_owned()),
            TableCell::Number(fit.adjusted_r_squared),
        ],
        vec![
            TableCell::Text("Residual standard error".to_owned()),
            TableCell::Number(Some(fit.residual_std_error)),
        ],
    ];
    let mut warnings = Vec::new();
    if dropped_rows > 0 {
        warnings.push(ResultWarning {
            code: "W_LISTWISE_DELETION".to_owned(),
            message_id: format!(
                "{dropped_rows} baris dengan nilai hilang dikeluarkan secara listwise."
            ),
            message_en: format!("{dropped_rows} rows with missing values were removed listwise."),
        });
    }
    Ok((
        vec![
            ResultBlock::Table(TableBlock {
                id: "ols.coefficients".to_owned(),
                title: "OLS Coefficients".to_owned(),
                columns: vec![
                    table_column("term", "Term", "text", 0),
                    table_column("estimate", "Estimate", "num", 8),
                    table_column("standard_error", "Std. Error", "num", 8),
                ],
                rows: coefficient_rows,
                notes: vec![if frequency_weights.is_some() {
                    "Frequency-weighted least squares uses square-root-scaled QR; classical homoskedastic standard errors and residual degrees of freedom use the effective replicated-case count.".to_owned()
                } else {
                    "Coefficients are estimated by Householder QR; standard errors use the homoskedastic OLS covariance estimate.".to_owned()
                }],
            }),
            ResultBlock::Table(TableBlock {
                id: "ols.fit".to_owned(),
                title: "Model Fit".to_owned(),
                columns: vec![
                    table_column("statistic", "Statistic", "text", 0),
                    table_column("value", "Value", "num", 8),
                ],
                rows: fit_rows,
                notes: if frequency_weights.is_some() {
                    vec!["Frequency-weighted fit statistics use effective N equal to the complete-case weight sum; zero weights are excluded without being counted as missing.".to_owned()]
                } else {
                    vec!["R squared is uncentered when no intercept is fitted.".to_owned()]
                },
            }),
        ],
        warnings,
    ))
}

fn table_column(key: &str, label: &str, format: &str, decimals: u32) -> TableColumn {
    TableColumn {
        key: key.to_owned(),
        label: label.to_owned(),
        align: if format == "text" { "left" } else { "right" }.to_owned(),
        format: format.to_owned(),
        decimals,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Barrier};
    use std::time::{Duration, Instant};

    use super::{
        fit_frequency_weighted_ols, fit_frequency_weighted_ols_cancellable, fit_ols,
        fit_ols_cancellable, run_method, summarize_column, summarize_column_frequency_weighted,
        summarize_numeric, summarize_numeric_cancellable, CompatibilityProfile, EngineError,
        MethodOptionValue, MethodRequest, ResultBlock, SemModelSpecification, COCHRAN_Q_ID,
        COHENS_KAPPA_ID, DESCRIPTIVES_FREQUENCIES_ID, LILLIEFORS_ID, MANTEL_HAENSZEL_ID,
        MCNEMAR_ID,
    };
    use stat_data::{Column, ColumnData, Dataset, DatasetHistory, DatasetOperation, Value};
    use stat_linalg::{LinalgError, Matrix};

    fn number_cell(cell: &super::TableCell) -> f64 {
        match cell {
            super::TableCell::Number(Some(value)) => *value,
            other => panic!("expected numeric cell, found {other:?}"),
        }
    }

    fn assert_close(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "actual {actual}, expected {expected}, tolerance {tolerance}"
        );
    }

    #[test]
    fn pearson_correlation_matches_saved_fixture_and_alternative_tests() {
        let x = [
            -5.5, -4.5, -3.5, -2.5, -1.5, -0.5, 0.5, 1.5, 2.5, 3.5, 4.5, 5.5,
        ];
        let y = [
            -5.8, -2.1, -0.4, -2.7, -3.0, 0.7, 2.4, 0.1, -0.2, 3.5, 5.2, 2.9,
        ];
        let dataset = Dataset::new(
            "pearson-fixture",
            "Pearson fixture",
            x.len(),
            vec![
                Column::new("u", ColumnData::F64(x.iter().copied().map(Some).collect())).unwrap(),
                Column::new("v", ColumnData::F64(y.iter().copied().map(Some).collect())).unwrap(),
            ],
        )
        .unwrap();
        let mut request = MethodRequest::new(
            super::PEARSON_ID,
            "pearson-fixture",
            CompatibilityProfile::Neutral,
        );
        request
            .roles
            .insert("variables".into(), vec!["u".into(), "v".into()]);
        let result = run_method(&dataset, &request).unwrap();
        let ResultBlock::Table(table) = &result.blocks[0] else {
            panic!("Pearson correlation output should be a table");
        };
        assert_eq!(table.id, "correlation.pearson");
        assert_eq!(table.rows[0][2], super::TableCell::Integer(10));
        assert_eq!(table.rows[0][6], super::TableCell::Integer(12));
        assert_close(number_cell(&table.rows[0][0]), 0.8519077028271024, 1.0e-12);
        assert_close(number_cell(&table.rows[0][1]), 5.14418573931243, 1.0e-12);
        assert_close(
            number_cell(&table.rows[0][3]),
            0.00043510592988375146,
            1.0e-10,
        );
        assert_close(number_cell(&table.rows[0][4]), 0.5439487037761002, 1.0e-10);
        assert_close(number_cell(&table.rows[0][5]), 0.957618770003836, 1.0e-10);

        for case in 1..12 {
            let shift = case as f64 * 0.05;
            let shifted_dataset = Dataset::new(
                format!("pearson-fixture-{case}"),
                "Shifted Pearson fixture",
                x.len(),
                vec![
                    Column::new("u", ColumnData::F64(x.iter().copied().map(Some).collect()))
                        .unwrap(),
                    Column::new(
                        "v",
                        ColumnData::F64(y.iter().map(|value| Some(value + shift)).collect()),
                    )
                    .unwrap(),
                ],
            )
            .unwrap();
            let mut shifted_request = request.clone();
            shifted_request.dataset_id = format!("pearson-fixture-{case}");
            let shifted = run_method(&shifted_dataset, &shifted_request).unwrap();
            let ResultBlock::Table(shifted_table) = &shifted.blocks[0] else {
                panic!("Pearson correlation output should be a table");
            };
            for (actual, expected) in [
                (number_cell(&shifted_table.rows[0][0]), 0.8519077028271024),
                (number_cell(&shifted_table.rows[0][1]), 5.14418573931243),
                (
                    number_cell(&shifted_table.rows[0][3]),
                    0.00043510592988375146,
                ),
                (number_cell(&shifted_table.rows[0][4]), 0.5439487037761002),
                (number_cell(&shifted_table.rows[0][5]), 0.957618770003836),
            ] {
                assert_close(actual, expected, 1.0e-10);
            }
        }

        let mut greater_request = request.clone();
        greater_request.options.insert(
            "alternative".into(),
            MethodOptionValue::String("greater".into()),
        );
        let greater = run_method(&dataset, &greater_request).unwrap();
        let ResultBlock::Table(greater_table) = &greater.blocks[0] else {
            panic!("Pearson correlation output should be a table");
        };
        assert_close(
            number_cell(&greater_table.rows[0][3]),
            number_cell(&table.rows[0][3]) / 2.0,
            1.0e-12,
        );
        let mut less_request = request;
        less_request.options.insert(
            "alternative".into(),
            MethodOptionValue::String("less".into()),
        );
        let less = run_method(&dataset, &less_request).unwrap();
        let ResultBlock::Table(less_table) = &less.blocks[0] else {
            panic!("Pearson correlation output should be a table");
        };
        assert_close(
            number_cell(&less_table.rows[0][3]),
            1.0 - number_cell(&table.rows[0][3]) / 2.0,
            1.0e-12,
        );
    }

    #[test]
    fn pearson_correlation_frequency_weights_match_replication_and_missing_policy() {
        let x = [1.0, 2.0, 4.0, 5.0, 6.0];
        let y = [2.0, 1.0, 3.0, 7.0, 5.0];
        let weights = [1_i64, 2, 1, 3, 2];
        let raw = Dataset::new(
            "pearson-weighted",
            "Weighted Pearson data",
            x.len(),
            vec![
                Column::new("x", ColumnData::F64(x.iter().copied().map(Some).collect())).unwrap(),
                Column::new("y", ColumnData::F64(y.iter().copied().map(Some).collect())).unwrap(),
                Column::new(
                    "freq",
                    ColumnData::I64(weights.iter().copied().map(Some).collect()),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let mut history = DatasetHistory::new(raw);
        history
            .apply(DatasetOperation::SetWeightColumn {
                column: Some("freq".into()),
            })
            .unwrap();
        let weighted_dataset = history.current_dataset();
        let mut request = MethodRequest::new(
            super::PEARSON_ID,
            "pearson-weighted",
            CompatibilityProfile::Neutral,
        );
        request
            .roles
            .insert("variables".into(), vec!["x".into(), "y".into()]);
        let weighted = run_method(weighted_dataset, &request).unwrap();
        let ResultBlock::Table(weighted_table) = &weighted.blocks[0] else {
            panic!("Pearson correlation output should be a table");
        };
        assert_eq!(weighted_table.rows[0][6], super::TableCell::Integer(9));

        let mut repeated_x = Vec::new();
        let mut repeated_y = Vec::new();
        for row in 0..x.len() {
            for _ in 0..weights[row] {
                repeated_x.push(Some(x[row]));
                repeated_y.push(Some(y[row]));
            }
        }
        let repeated = Dataset::new(
            "pearson-replicated",
            "Replicated Pearson data",
            repeated_x.len(),
            vec![
                Column::new("x", ColumnData::F64(repeated_x)).unwrap(),
                Column::new("y", ColumnData::F64(repeated_y)).unwrap(),
            ],
        )
        .unwrap();
        let mut repeated_request = request.clone();
        repeated_request.dataset_id = "pearson-replicated".into();
        let repeated_result = run_method(&repeated, &repeated_request).unwrap();
        let ResultBlock::Table(repeated_table) = &repeated_result.blocks[0] else {
            panic!("Pearson correlation output should be a table");
        };
        for column in [0_usize, 1, 3, 4, 5] {
            assert_close(
                number_cell(&weighted_table.rows[0][column]),
                number_cell(&repeated_table.rows[0][column]),
                1.0e-12,
            );
        }

        let missing_dataset = Dataset::new(
            "pearson-missing",
            "Pearson data with missing case",
            4,
            vec![
                Column::new(
                    "x",
                    ColumnData::F64(vec![Some(1.0), Some(2.0), None, Some(4.0)]),
                )
                .unwrap(),
                Column::new(
                    "y",
                    ColumnData::F64(vec![Some(4.0), Some(3.0), Some(2.0), Some(1.0)]),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let mut missing_request = MethodRequest::new(
            super::PEARSON_ID,
            "pearson-missing",
            CompatibilityProfile::Neutral,
        );
        missing_request
            .roles
            .insert("variables".into(), vec!["x".into(), "y".into()]);
        assert!(matches!(
            run_method(&missing_dataset, &missing_request),
            Err(EngineError::InvalidRequest(_))
        ));
        missing_request
            .options
            .insert("na_action".into(), MethodOptionValue::String("omit".into()));
        let omitted = run_method(&missing_dataset, &missing_request).unwrap();
        assert_eq!(omitted.warnings.len(), 1);
        let ResultBlock::Table(omitted_table) = &omitted.blocks[0] else {
            panic!("Pearson correlation output should be a table");
        };
        assert_eq!(omitted_table.rows[0][6], super::TableCell::Integer(3));
    }

    #[test]
    fn spearman_correlation_matches_saved_tied_rank_fixture_variants() {
        let x = [1_i64, 2, 2, 4, 5, 6, 7, 7, 9, 10, 11, 12];
        let base_y = [
            2.0, 1.0, 3.0, 5.0, 4.0, 7.0, 6.0, 8.0, 10.0, 9.0, 12.0, 11.0,
        ];
        for case in 1..=12 {
            let last_value = [11.4, 11.8, 12.2, 11.0][(case - 1) % 4];
            let mut y = base_y;
            y[11] = last_value;
            let dataset_id = format!("spearman-fixture-{case}");
            let dataset = Dataset::new(
                dataset_id.clone(),
                "Spearman tied-rank fixture",
                x.len(),
                vec![
                    Column::new("x", ColumnData::I64(x.iter().copied().map(Some).collect()))
                        .unwrap(),
                    Column::new("y", ColumnData::F64(y.iter().copied().map(Some).collect()))
                        .unwrap(),
                ],
            )
            .unwrap();
            let mut request = MethodRequest::new(
                super::SPEARMAN_ID,
                dataset_id,
                CompatibilityProfile::Neutral,
            );
            request
                .roles
                .insert("variables".into(), vec!["x".into(), "y".into()]);
            request
                .options
                .insert("exact".into(), MethodOptionValue::Boolean(false));
            request
                .options
                .insert("continuity".into(), MethodOptionValue::Boolean(false));
            let result = run_method(&dataset, &request).unwrap();
            let ResultBlock::Table(table) = &result.blocks[0] else {
                panic!("Spearman output should be a table");
            };
            assert_eq!(table.id, "correlation.spearman");
            assert_eq!(table.rows[0][2], super::TableCell::Integer(10));
            assert_eq!(table.rows[0][4], super::TableCell::Integer(12));
            let (expected_rho, expected_statistic, expected_p) = if last_value > 12.0 {
                (0.9614094269768305, 11.036903884626474, 6.317086580575409e-7)
            } else {
                (
                    0.9543918399186054,
                    13.043933783278845,
                    1.4393331974339716e-6,
                )
            };
            assert_close(number_cell(&table.rows[0][0]), expected_rho, 1.0e-10);
            assert_close(number_cell(&table.rows[0][1]), expected_statistic, 1.0e-10);
            assert_close(number_cell(&table.rows[0][3]), expected_p, 1.0e-10);
        }
    }

    #[test]
    fn wilcoxon_signed_rank_matches_saved_oracle_fixtures() {
        let base_first = [4.0, 5.0, 6.0, 8.0, 10.0, 11.0, 13.0, 14.0];
        let base_second = [2.0, 3.0, 5.0, 6.0, 6.0, 7.0, 9.0, 11.0];
        for case in 1..=12 {
            let first = base_first
                .iter()
                .map(|value| Some(*value + case as f64 / 10.0))
                .collect();
            let second = base_second
                .iter()
                .map(|value| Some(*value + case as f64 / 20.0))
                .collect();
            let dataset_id = format!("wilcoxon-fixture-{case}");
            let dataset = Dataset::new(
                dataset_id.clone(),
                "Wilcoxon signed-rank oracle fixture",
                8,
                vec![
                    Column::new("a", ColumnData::F64(first)).unwrap(),
                    Column::new("b", ColumnData::F64(second)).unwrap(),
                ],
            )
            .unwrap();
            let mut request = MethodRequest::new(
                super::WILCOXON_ID,
                dataset_id,
                CompatibilityProfile::Neutral,
            );
            request.roles.insert("first".into(), vec!["a".into()]);
            request.roles.insert("second".into(), vec!["b".into()]);
            request
                .options
                .insert("exact".into(), MethodOptionValue::Boolean(false));
            request
                .options
                .insert("continuity".into(), MethodOptionValue::Boolean(false));
            request.options.insert(
                "alternative".into(),
                MethodOptionValue::String("two.sided".to_owned()),
            );
            let result = run_method(&dataset, &request).unwrap();
            let ResultBlock::Table(table) = &result.blocks[0] else {
                panic!("Wilcoxon signed-rank output should be a table");
            };
            assert_eq!(table.id, "nonpar.wilcoxon");
            assert_close(number_cell(&table.rows[0][0]), 36.0, 1.0e-12);
            let expected_p = if case == 5 || case == 10 {
                0.010909498364269243
            } else {
                0.011209733383895193
            };
            assert_close(number_cell(&table.rows[0][1]), expected_p, 1.0e-10);
            assert_eq!(table.rows[0][2], super::TableCell::Integer(8));
        }
    }

    #[test]
    fn mann_whitney_matches_saved_oracle_fixtures() {
        let base_a = [4.0, 5.0, 6.0, 8.0, 10.0, 11.0, 13.0, 14.0];
        let base_b = [2.0, 3.0, 5.0, 6.0, 6.0, 7.0, 9.0, 11.0];
        for case in 1..=12 {
            let a = base_a
                .iter()
                .map(|value| Some(*value + case as f64 / 10.0))
                .collect();
            let b = base_b
                .iter()
                .map(|value| Some(*value + case as f64 / 20.0))
                .collect();
            let dataset_id = format!("mann-whitney-fixture-{case}");
            let dataset = Dataset::new(
                dataset_id.clone(),
                "Mann–Whitney oracle fixture",
                8,
                vec![
                    Column::new("a", ColumnData::F64(a)).unwrap(),
                    Column::new("b", ColumnData::F64(b)).unwrap(),
                ],
            )
            .unwrap();
            let mut request = MethodRequest::new(
                super::MANN_WHITNEY_ID,
                dataset_id,
                CompatibilityProfile::Neutral,
            );
            request.roles.insert("group_a".into(), vec!["a".into()]);
            request.roles.insert("group_b".into(), vec!["b".into()]);
            request
                .options
                .insert("exact".into(), MethodOptionValue::Boolean(false));
            request
                .options
                .insert("continuity".into(), MethodOptionValue::Boolean(false));
            request.options.insert(
                "alternative".into(),
                MethodOptionValue::String("two.sided".to_owned()),
            );
            let result = run_method(&dataset, &request).unwrap();
            let ResultBlock::Table(table) = &result.blocks[0] else {
                panic!("Mann–Whitney output should be a table");
            };
            assert_eq!(table.id, "nonpar.mann_whitney");
            assert_close(number_cell(&table.rows[0][0]), 47.0, 1.0e-12);
            assert_close(number_cell(&table.rows[0][1]), 0.11491644639641252, 1.0e-10);
            assert_eq!(table.rows[0][2], super::TableCell::Integer(8));
            assert_eq!(table.rows[0][3], super::TableCell::Integer(8));
        }
    }

    #[test]
    fn cronbach_alpha_matches_saved_oracle_fixtures() {
        let base_items = [
            [1.0, 2.0, 3.0, 2.0, 4.0, 3.0, 5.0, 4.0, 2.0, 5.0, 3.0, 4.0],
            [2.0, 1.0, 3.0, 3.0, 5.0, 4.0, 4.0, 5.0, 2.0, 4.0, 3.0, 5.0],
            [1.0, 3.0, 2.0, 4.0, 3.0, 5.0, 4.0, 5.0, 1.0, 4.0, 2.0, 3.0],
        ];
        let item2_noise = [
            0.0, 1.0, -1.0, 0.0, 2.0, -2.0, 1.0, 0.0, -1.0, 2.0, -2.0, 1.0,
        ];
        let item3_noise = [
            1.0, 0.0, 1.0, -1.0, 0.0, -1.0, 2.0, -2.0, 1.0, 0.0, -1.0, 1.0,
        ];
        let expected = [
            0.8158703705562862,
            0.821386101439934,
            0.826554163796268,
            0.8313690123933001,
            0.8358264186773703,
            0.839923469387755,
            0.8436585538284505,
            0.8470313403046231,
            0.8500427423847955,
            0.8526948757830695,
            0.8549910067663377,
            0.8569354930779622,
        ];
        for case in 1..=12 {
            let mut item_columns = Vec::new();
            for (item, base_item) in base_items.iter().enumerate() {
                let mut values = Vec::new();
                for row in 0..12 {
                    let value = match item {
                        0 => base_item[row] + case as f64 / 100.0,
                        1 => base_item[row] + (case as f64 - 6.0) / 30.0 * item2_noise[row],
                        _ => base_item[row] + (case as f64 - 6.0) / 45.0 * item3_noise[row],
                    };
                    values.push(Some(value));
                }
                item_columns.push(
                    Column::new(format!("item{}", item + 1), ColumnData::F64(values)).unwrap(),
                );
            }
            let dataset_id = format!("cronbach-fixture-{case}");
            let dataset = Dataset::new(
                dataset_id.clone(),
                "Cronbach alpha oracle fixture",
                12,
                item_columns,
            )
            .unwrap();
            let mut request = MethodRequest::new(
                super::CRONBACH_ALPHA_ID,
                dataset_id,
                CompatibilityProfile::Neutral,
            );
            request.roles.insert(
                "items".into(),
                vec!["item1".into(), "item2".into(), "item3".into()],
            );
            let result = run_method(&dataset, &request).unwrap();
            let ResultBlock::Table(table) = &result.blocks[0] else {
                panic!("Cronbach alpha output should be a table");
            };
            assert_eq!(table.id, "reliability.cronbach_alpha");
            assert_close(number_cell(&table.rows[0][0]), expected[case - 1], 1.0e-10);
            assert_eq!(table.rows[0][1], super::TableCell::Integer(12));
            assert_eq!(table.rows[0][2], super::TableCell::Integer(3));
        }
    }

    #[test]
    fn cronbach_alpha_frequency_weights_match_replication_and_standardized_mode() {
        let items = [
            [1.0, 2.0, 3.0, 2.0, 4.0, 5.0],
            [2.0, 1.0, 3.0, 4.0, 3.0, 5.0],
            [1.0, 3.0, 2.0, 4.0, 5.0, 4.0],
        ];
        let frequency = [1_i64, 2, 1, 2, 1, 1];
        let mut columns = Vec::new();
        for (index, values) in items.iter().enumerate() {
            columns.push(
                Column::new(
                    format!("item{}", index + 1),
                    ColumnData::F64(values.iter().copied().map(Some).collect()),
                )
                .unwrap(),
            );
        }
        columns.push(
            Column::new(
                "frequency",
                ColumnData::I64(frequency.iter().copied().map(Some).collect()),
            )
            .unwrap(),
        );
        let raw = Dataset::new(
            "alpha-weighted",
            "Weighted Cronbach alpha data",
            frequency.len(),
            columns,
        )
        .unwrap();
        let mut history = DatasetHistory::new(raw);
        history
            .apply(DatasetOperation::SetWeightColumn {
                column: Some("frequency".into()),
            })
            .unwrap();
        let mut weighted_request = MethodRequest::new(
            super::CRONBACH_ALPHA_ID,
            "alpha-weighted",
            CompatibilityProfile::Neutral,
        );
        weighted_request.roles.insert(
            "items".into(),
            vec!["item1".into(), "item2".into(), "item3".into()],
        );
        weighted_request
            .options
            .insert("standardized".into(), MethodOptionValue::Boolean(true));
        let weighted = run_method(history.current_dataset(), &weighted_request).unwrap();
        let ResultBlock::Table(weighted_table) = &weighted.blocks[0] else {
            panic!("Cronbach alpha output should be a table");
        };
        assert_eq!(weighted_table.rows[0][1], super::TableCell::Integer(8));

        let mut expanded_columns = Vec::new();
        for (index, values) in items.iter().enumerate() {
            let mut expanded = Vec::new();
            for (row, value) in values.iter().copied().enumerate() {
                for _ in 0..frequency[row] {
                    expanded.push(Some(value));
                }
            }
            expanded_columns.push(
                Column::new(format!("item{}", index + 1), ColumnData::F64(expanded)).unwrap(),
            );
        }
        let expanded_id = "alpha-expanded";
        let expanded_rows = frequency.iter().map(|value| *value as usize).sum();
        let expanded_dataset = Dataset::new(
            expanded_id,
            "Replicated Cronbach alpha data",
            expanded_rows,
            expanded_columns,
        )
        .unwrap();
        let mut expanded_request = weighted_request.clone();
        expanded_request.dataset_id = expanded_id.to_owned();
        let replicated = run_method(&expanded_dataset, &expanded_request).unwrap();
        let ResultBlock::Table(replicated_table) = &replicated.blocks[0] else {
            panic!("Cronbach alpha output should be a table");
        };
        assert_close(
            number_cell(&weighted_table.rows[0][0]),
            number_cell(&replicated_table.rows[0][0]),
            1.0e-12,
        );
    }

    #[test]
    fn partial_correlation_matches_saved_oracle_fixtures() {
        let controls = [1.0, 3.0, 2.0, 5.0, 4.0, 6.0, 5.0, 8.0, 7.0, 10.0, 9.0, 11.0];
        let x_noise = [-1.0, 0.5, 0.0, 0.5];
        let y_noise = [1.0, -1.0, 0.25, -0.25];
        let trend = [
            0.0, 1.0, -1.0, 0.0, 2.0, -2.0, 1.0, 0.0, -1.0, 2.0, -2.0, 1.0,
        ];
        let expected = [
            (0.5954415304248786, 2.223459799103052, 0.05326242662658053),
            (0.5899996401690042, 2.1922110854686183, 0.056047867151928096),
            (0.5835389629479085, 2.155706091832768, 0.05948175006881336),
            (0.5760234768020133, 2.1140204934337037, 0.06365283516501401),
            (0.5674300684193035, 2.0673373429821695, 0.06865952010234723),
            (0.5577504500067537, 2.0159443605650034, 0.0746088848334379),
            (0.5469926354914193, 1.9602252522348926, 0.0816148517437877),
            (0.5351818303987537, 1.9006456516022834, 0.08979533667079036),
            (0.5223606233433964, 1.8377348604303936, 0.0992683510980227),
            (0.5085884174934293, 1.7720649731944822, 0.11014713724164947),
            (0.4939401023383835, 1.7042291434993215, 0.12253456288480116),
            (0.47850403169303946, 1.6348206765837245, 0.13651714887400707),
        ];
        for case in 1..=12 {
            let mut x = Vec::new();
            let mut y = Vec::new();
            for row in 0..12 {
                let x_value = (row + 1) as f64 + x_noise[row % 4] + case as f64 / 20.0;
                let y_value = 0.3 * x_value
                    + 0.8 * controls[row]
                    + y_noise[row % 4]
                    + (case as f64 - 6.0) / 40.0 * trend[row];
                x.push(Some(x_value));
                y.push(Some(y_value));
            }
            let dataset_id = format!("partial-correlation-fixture-{case}");
            let dataset = Dataset::new(
                dataset_id.clone(),
                "Partial-correlation oracle fixture",
                x.len(),
                vec![
                    Column::new("x", ColumnData::F64(x)).unwrap(),
                    Column::new("y", ColumnData::F64(y)).unwrap(),
                    Column::new(
                        "control",
                        ColumnData::F64(controls.iter().copied().map(Some).collect()),
                    )
                    .unwrap(),
                ],
            )
            .unwrap();
            let mut request = MethodRequest::new(
                super::PARTIAL_CORR_ID,
                dataset_id,
                CompatibilityProfile::Neutral,
            );
            request
                .roles
                .insert("variables".into(), vec!["x".into(), "y".into()]);
            request
                .roles
                .insert("controls".into(), vec!["control".into()]);
            let result = run_method(&dataset, &request).unwrap();
            let ResultBlock::Table(table) = &result.blocks[0] else {
                panic!("partial-correlation output should be a table");
            };
            assert_eq!(table.id, "correlation.partial");
            assert_eq!(table.rows[0][2], super::TableCell::Integer(9));
            assert_eq!(table.rows[0][4], super::TableCell::Integer(12));
            let (expected_r, expected_t, expected_p) = expected[case - 1];
            assert_close(number_cell(&table.rows[0][0]), expected_r, 1.0e-10);
            assert_close(number_cell(&table.rows[0][1]), expected_t, 1.0e-10);
            assert_close(number_cell(&table.rows[0][3]), expected_p, 1.0e-10);
        }
    }

    #[test]
    fn partial_correlation_frequency_weights_match_replication() {
        let x = [1.0, 2.2, 3.4, 4.1, 5.8, 6.2, 7.6, 8.3];
        let y = [2.0, 1.5, 3.8, 5.2, 4.5, 6.9, 7.1, 8.8];
        let control = [1.0, 2.0, 1.5, 3.0, 2.5, 4.0, 3.5, 5.0];
        let frequency = [1_i64, 2, 1, 2, 1, 2, 1, 1];
        let raw = Dataset::new(
            "partial-weighted",
            "Weighted partial-correlation data",
            x.len(),
            vec![
                Column::new("x", ColumnData::F64(x.iter().copied().map(Some).collect())).unwrap(),
                Column::new("y", ColumnData::F64(y.iter().copied().map(Some).collect())).unwrap(),
                Column::new(
                    "control",
                    ColumnData::F64(control.iter().copied().map(Some).collect()),
                )
                .unwrap(),
                Column::new(
                    "frequency",
                    ColumnData::I64(frequency.iter().copied().map(Some).collect()),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let mut history = DatasetHistory::new(raw);
        history
            .apply(DatasetOperation::SetWeightColumn {
                column: Some("frequency".into()),
            })
            .unwrap();
        let mut weighted_request = MethodRequest::new(
            super::PARTIAL_CORR_ID,
            "partial-weighted",
            CompatibilityProfile::Neutral,
        );
        weighted_request
            .roles
            .insert("variables".into(), vec!["x".into(), "y".into()]);
        weighted_request
            .roles
            .insert("controls".into(), vec!["control".into()]);
        let weighted = run_method(history.current_dataset(), &weighted_request).unwrap();
        let ResultBlock::Table(weighted_table) = &weighted.blocks[0] else {
            panic!("partial-correlation output should be a table");
        };
        assert_eq!(weighted_table.rows[0][4], super::TableCell::Integer(11));

        let mut expanded_x = Vec::new();
        let mut expanded_y = Vec::new();
        let mut expanded_control = Vec::new();
        for row in 0..x.len() {
            for _ in 0..frequency[row] {
                expanded_x.push(Some(x[row]));
                expanded_y.push(Some(y[row]));
                expanded_control.push(Some(control[row]));
            }
        }
        let expanded_id = "partial-expanded";
        let expanded = Dataset::new(
            expanded_id,
            "Replicated partial-correlation data",
            expanded_x.len(),
            vec![
                Column::new("x", ColumnData::F64(expanded_x)).unwrap(),
                Column::new("y", ColumnData::F64(expanded_y)).unwrap(),
                Column::new("control", ColumnData::F64(expanded_control)).unwrap(),
            ],
        )
        .unwrap();
        let mut expanded_request = weighted_request.clone();
        expanded_request.dataset_id = expanded_id.to_owned();
        let repeated = run_method(&expanded, &expanded_request).unwrap();
        let ResultBlock::Table(repeated_table) = &repeated.blocks[0] else {
            panic!("partial-correlation output should be a table");
        };
        for column in [0_usize, 1, 3] {
            assert_close(
                number_cell(&weighted_table.rows[0][column]),
                number_cell(&repeated_table.rows[0][column]),
                1.0e-10,
            );
        }
    }

    #[test]
    fn kendall_tau_b_matches_saved_tied_rank_fixtures() {
        let x = [1_i64, 2, 2, 4, 5, 6, 7, 7, 9, 10, 11, 12];
        let base_y = [
            2.0, 1.0, 3.0, 5.0, 4.0, 7.0, 6.0, 8.0, 10.0, 9.0, 12.0, 11.0,
        ];
        for case in 1..=12 {
            let last_value = [11.4, 11.8, 12.2, 11.0][(case - 1) % 4];
            let mut y = base_y;
            y[11] = last_value;
            let dataset_id = format!("kendall-fixture-{case}");
            let dataset = Dataset::new(
                dataset_id.clone(),
                "Kendall tied-rank fixture",
                x.len(),
                vec![
                    Column::new("x", ColumnData::I64(x.iter().copied().map(Some).collect()))
                        .unwrap(),
                    Column::new("y", ColumnData::F64(y.iter().copied().map(Some).collect()))
                        .unwrap(),
                ],
            )
            .unwrap();
            let mut request =
                MethodRequest::new(super::KENDALL_ID, dataset_id, CompatibilityProfile::Neutral);
            request
                .roles
                .insert("variables".into(), vec!["x".into(), "y".into()]);
            request
                .options
                .insert("exact".into(), MethodOptionValue::Boolean(false));
            request
                .options
                .insert("continuity".into(), MethodOptionValue::Boolean(false));
            let result = run_method(&dataset, &request).unwrap();
            let ResultBlock::Table(table) = &result.blocks[0] else {
                panic!("Kendall output should be a table");
            };
            assert_eq!(table.id, "correlation.kendall_tau_b");
            assert_eq!(table.rows[0][3], super::TableCell::Integer(12));
            let (expected_tau, expected_z, expected_p) = if last_value > 12.0 {
                (0.8616404368553291, 3.8582477822668526, 0.000114202837643237)
            } else {
                (0.8308675641104959, 3.720453218614465, 0.0001988655780316171)
            };
            assert_close(number_cell(&table.rows[0][0]), expected_tau, 1.0e-10);
            assert_close(number_cell(&table.rows[0][1]), expected_z, 1.0e-10);
            assert_close(number_cell(&table.rows[0][2]), expected_p, 1.0e-10);
        }
    }

    #[test]
    fn spearman_frequency_weights_match_replication_and_missing_policy() {
        let x = [1.0, 2.0, 2.0, 4.0, 5.0];
        let y = [3.0, 1.0, 2.0, 5.0, 4.0];
        let frequencies = [1_i64, 2, 1, 2, 1];
        let raw = Dataset::new(
            "spearman-weighted",
            "Weighted Spearman data",
            x.len(),
            vec![
                Column::new("x", ColumnData::F64(x.iter().copied().map(Some).collect())).unwrap(),
                Column::new("y", ColumnData::F64(y.iter().copied().map(Some).collect())).unwrap(),
                Column::new(
                    "freq",
                    ColumnData::I64(frequencies.iter().copied().map(Some).collect()),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let mut history = DatasetHistory::new(raw);
        history
            .apply(DatasetOperation::SetWeightColumn {
                column: Some("freq".into()),
            })
            .unwrap();
        let mut weighted_request = MethodRequest::new(
            super::SPEARMAN_ID,
            "spearman-weighted",
            CompatibilityProfile::Neutral,
        );
        weighted_request
            .roles
            .insert("variables".into(), vec!["x".into(), "y".into()]);
        let weighted = run_method(history.current_dataset(), &weighted_request).unwrap();
        let ResultBlock::Table(weighted_table) = &weighted.blocks[0] else {
            panic!("Spearman output should be a table");
        };
        assert_eq!(weighted_table.rows[0][4], super::TableCell::Integer(7));

        let mut expanded_x = Vec::new();
        let mut expanded_y = Vec::new();
        for row in 0..x.len() {
            for _ in 0..frequencies[row] {
                expanded_x.push(Some(x[row]));
                expanded_y.push(Some(y[row]));
            }
        }
        let expanded = Dataset::new(
            "spearman-expanded",
            "Expanded Spearman data",
            expanded_x.len(),
            vec![
                Column::new("x", ColumnData::F64(expanded_x)).unwrap(),
                Column::new("y", ColumnData::F64(expanded_y)).unwrap(),
            ],
        )
        .unwrap();
        let mut expanded_request = weighted_request.clone();
        expanded_request.dataset_id = "spearman-expanded".into();
        let expanded_result = run_method(&expanded, &expanded_request).unwrap();
        let ResultBlock::Table(expanded_table) = &expanded_result.blocks[0] else {
            panic!("Spearman output should be a table");
        };
        for column in [0_usize, 1, 3] {
            assert_close(
                number_cell(&weighted_table.rows[0][column]),
                number_cell(&expanded_table.rows[0][column]),
                1.0e-12,
            );
        }

        let missing = Dataset::new(
            "spearman-missing",
            "Spearman missing case",
            4,
            vec![
                Column::new(
                    "x",
                    ColumnData::F64(vec![Some(1.0), Some(2.0), None, Some(4.0)]),
                )
                .unwrap(),
                Column::new(
                    "y",
                    ColumnData::F64(vec![Some(2.0), Some(4.0), Some(3.0), Some(1.0)]),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let mut missing_request = MethodRequest::new(
            super::SPEARMAN_ID,
            "spearman-missing",
            CompatibilityProfile::Neutral,
        );
        missing_request
            .roles
            .insert("variables".into(), vec!["x".into(), "y".into()]);
        assert!(matches!(
            run_method(&missing, &missing_request),
            Err(EngineError::InvalidRequest(_))
        ));
        missing_request
            .options
            .insert("na_action".into(), MethodOptionValue::String("omit".into()));
        let omitted = run_method(&missing, &missing_request).unwrap();
        assert_eq!(omitted.warnings.len(), 1);
        let ResultBlock::Table(omitted_table) = &omitted.blocks[0] else {
            panic!("Spearman output should be a table");
        };
        assert_eq!(omitted_table.rows[0][4], super::TableCell::Integer(3));
    }

    #[test]
    fn summary_reports_missing_and_type7_quantiles() {
        let summary =
            summarize_numeric(&[Some(1.0), Some(2.0), None, Some(4.0), Some(5.0)]).unwrap();
        assert_eq!(summary.n, 4);
        assert_eq!(summary.missing, 1);
        assert_close(summary.mean, 3.0, 1.0e-12);
        assert_close(
            summary.sample_std_dev.unwrap(),
            (10.0_f64 / 3.0).sqrt(),
            1.0e-12,
        );
        assert_close(summary.q1, 1.75, 1.0e-12);
        assert_close(summary.median, 3.0, 1.0e-12);
        assert_close(summary.q3, 4.25, 1.0e-12);
        assert_close(summary.iqr, 2.5, 1.0e-12);
    }

    #[test]
    fn summary_computes_adjusted_shape_moments_standard_errors_and_t_interval() {
        let summary =
            summarize_numeric(&[Some(1.0), Some(2.0), Some(3.0), Some(4.0), Some(5.0)]).unwrap();
        assert_close(summary.mean, 3.0, 1.0e-14);
        assert_close(summary.sample_std_dev.unwrap(), 2.5_f64.sqrt(), 1.0e-14);
        assert_close(summary.skewness.unwrap(), 0.0, 1.0e-14);
        assert_close(summary.excess_kurtosis.unwrap(), -1.2, 1.0e-13);
        assert_close(
            summary.standard_error_skewness.unwrap(),
            (120.0_f64 / 144.0).sqrt(),
            1.0e-14,
        );
        assert_close(
            summary.standard_error_excess_kurtosis.unwrap(),
            2.0,
            1.0e-14,
        );
        let (lower, upper) = summary.mean_ci_95.unwrap();
        let expected_half_width = 2.776_445_105_197_8 * (2.5_f64 / 5.0).sqrt();
        assert_close(lower, 3.0 - expected_half_width, 2.0e-12);
        assert_close(upper, 3.0 + expected_half_width, 2.0e-12);
    }

    #[test]
    fn summary_shape_moments_are_bias_corrected_and_defined_by_sample_size() {
        let three = summarize_numeric(&[Some(1.0), Some(2.0), Some(4.0)]).unwrap();
        assert!(three.skewness.is_some());
        assert!(three.excess_kurtosis.is_none());
        assert!(three.standard_error_skewness.is_some());
        assert!(three.standard_error_excess_kurtosis.is_none());

        let constant = summarize_numeric(&[Some(7.0), Some(7.0), Some(7.0), Some(7.0)]).unwrap();
        assert_eq!(constant.skewness, None);
        assert_eq!(constant.excess_kurtosis, None);
        assert_eq!(constant.mean_ci_95, Some((7.0, 7.0)));
    }

    #[test]
    fn frequency_weighted_shape_moments_match_replicated_sample() {
        let column = Column::new(
            "x",
            ColumnData::F64(vec![Some(-2.0), Some(0.5), Some(3.0), Some(8.0)]),
        )
        .unwrap();
        let weighted =
            summarize_column_frequency_weighted(&column, &[Some(3), Some(2), Some(4), Some(1)])
                .unwrap();
        let expanded = summarize_numeric(&[
            Some(-2.0),
            Some(-2.0),
            Some(-2.0),
            Some(0.5),
            Some(0.5),
            Some(3.0),
            Some(3.0),
            Some(3.0),
            Some(3.0),
            Some(8.0),
        ])
        .unwrap();
        assert_close(
            weighted.skewness.unwrap(),
            expanded.skewness.unwrap(),
            1.0e-13,
        );
        assert_close(
            weighted.excess_kurtosis.unwrap(),
            expanded.excess_kurtosis.unwrap(),
            1.0e-13,
        );
        assert_close(
            weighted.mean_ci_95.unwrap().0,
            expanded.mean_ci_95.unwrap().0,
            1.0e-12,
        );
        assert_close(
            weighted.mean_ci_95.unwrap().1,
            expanded.mean_ci_95.unwrap().1,
            1.0e-12,
        );
    }

    #[test]
    fn student_t_quantile_handles_small_and_moderate_degrees_of_freedom() {
        assert_close(
            super::student_t_quantile(0.975, 1.0),
            12.706_204_736_432,
            5.0e-10,
        );
        assert_close(
            super::student_t_quantile(0.975, 9.0),
            2.262_157_162_741,
            1.0e-10,
        );
        assert_close(
            super::student_t_quantile(0.975, 30.0),
            2.042_272_456_301,
            2.0e-11,
        );
    }

    #[test]
    fn odd_non_power_of_two_samples_produce_exact_type7_quantiles() {
        let values = [6.0, 1.0, 5.0, 2.0, 4.0, 3.0, 7.0]
            .into_iter()
            .map(Some)
            .collect::<Vec<_>>();
        let summary = summarize_numeric(&values).unwrap();
        assert_close(summary.mean, 4.0, 1.0e-12);
        assert_close(summary.q1, 2.5, 1.0e-12);
        assert_close(summary.median, 4.0, 1.0e-12);
        assert_close(summary.q3, 5.5, 1.0e-12);
    }

    #[test]
    fn summary_rejects_empty_and_non_finite_input() {
        assert!(matches!(
            summarize_numeric(&[None, None]),
            Err(EngineError::EmptySample)
        ));
        assert!(matches!(
            summarize_numeric(&[Some(1.0), Some(f64::NAN)]),
            Err(EngineError::NonFiniteInput { index: 1 })
        ));
    }

    #[test]
    fn summary_accepts_a_real_numeric_data_column() {
        let column = Column::new("x", ColumnData::F64(vec![Some(2.0), Some(4.0)])).unwrap();
        let summary = summarize_column(&column).unwrap();
        assert_eq!(summary.n, 2);
        assert_close(summary.mean, 3.0, 1.0e-12);
    }

    #[test]
    fn column_summary_counts_user_missing_codes_and_accepts_integer_storage() {
        let column = Column::new(
            "score",
            ColumnData::I64(vec![Some(1), Some(-99), Some(3), None]),
        )
        .unwrap()
        .with_user_missing(vec![Value::I64(-99)])
        .unwrap();
        let summary = summarize_column(&column).unwrap();
        assert_eq!(summary.n, 2);
        assert_eq!(summary.missing, 2);
        assert_close(summary.mean, 2.0, 1.0e-12);
    }

    #[test]
    fn frequency_weighted_summary_matches_explicit_replication_and_missing_rules() {
        let column = Column::new(
            "score",
            ColumnData::F64(vec![Some(1.0), Some(2.0), None, Some(4.0), Some(99.0)]),
        )
        .unwrap()
        .with_user_missing(vec![Value::F64(99.0)])
        .unwrap();
        let weights = [Some(2), Some(1), Some(5), Some(0), None];
        let weighted = summarize_column_frequency_weighted(&column, &weights).unwrap();
        let expanded = summarize_numeric(&[Some(1.0), Some(1.0), Some(2.0)]).unwrap();
        assert_eq!(weighted.n, 3);
        assert_eq!(weighted.missing, 2);
        assert_close(weighted.mean, expanded.mean, 1.0e-12);
        assert_close(
            weighted.sample_std_dev.unwrap(),
            expanded.sample_std_dev.unwrap(),
            1.0e-12,
        );
        assert_close(
            weighted.standard_error_mean.unwrap(),
            expanded.standard_error_mean.unwrap(),
            1.0e-12,
        );
        assert_close(weighted.min, expanded.min, 1.0e-12);
        assert_close(weighted.q1, expanded.q1, 1.0e-12);
        assert_close(weighted.median, expanded.median, 1.0e-12);
        assert_close(weighted.q3, expanded.q3, 1.0e-12);
        assert_close(weighted.max, expanded.max, 1.0e-12);
        assert_close(weighted.iqr, expanded.iqr, 1.0e-12);
        assert!(matches!(
            summarize_column_frequency_weighted(&column, &[Some(0); 5]),
            Err(EngineError::EmptySample)
        ));
        assert!(matches!(
            summarize_column_frequency_weighted(&column, &[Some(1)]),
            Err(EngineError::InvalidRequest(_))
        ));
    }

    #[test]
    fn frequency_weighted_ols_matches_explicit_replication_in_general_and_polynomial_paths() {
        let x = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
        let y = [2.0, 4.0, 5.0, 8.0, 9.0, 11.0];
        let weights = [Some(1_u64), Some(2), Some(1), Some(3), Some(2), Some(1)];
        let matrix = Matrix::new(x.len(), 1, x.to_vec()).unwrap();
        let weighted = fit_frequency_weighted_ols(&matrix, &y, &weights, true).unwrap();
        let cancelled = AtomicBool::new(true);
        assert!(matches!(
            fit_frequency_weighted_ols_cancellable(&matrix, &y, &weights, true, &cancelled),
            Err(EngineError::Cancelled)
        ));
        let mut expanded_x = Vec::new();
        let mut expanded_y = Vec::new();
        for (row, weight) in weights.iter().enumerate() {
            for _ in 0..weight.unwrap_or(0) {
                expanded_x.push(x[row]);
                expanded_y.push(y[row]);
            }
        }
        let expanded_matrix = Matrix::new(expanded_x.len(), 1, expanded_x).unwrap();
        let expanded = fit_ols(&expanded_matrix, &expanded_y, true).unwrap();
        assert_eq!(weighted.nobs, expanded_y.len());
        assert_eq!(weighted.df_residual, expanded.df_residual);
        for (actual, expected) in weighted.coefficients.iter().zip(&expanded.coefficients) {
            assert_close(*actual, *expected, 1.0e-10);
        }
        for (actual, expected) in weighted
            .coefficient_standard_errors
            .iter()
            .zip(&expanded.coefficient_standard_errors)
        {
            assert_close(*actual, *expected, 1.0e-10);
        }
        assert_close(weighted.sse, expanded.sse, 1.0e-10);
        assert_close(weighted.tss, expanded.tss, 1.0e-10);
        assert_close(
            weighted.residual_std_error,
            expanded.residual_std_error,
            1.0e-10,
        );

        let polynomial_x = (0..9).map(|value| value as f64).collect::<Vec<_>>();
        let polynomial_y = polynomial_x
            .iter()
            .enumerate()
            .map(|(index, value)| {
                4.0 + 3.0 * value - 0.75 * value * value
                    + [0.2, -0.1, 0.3, -0.2, 0.1, -0.3, 0.25, -0.15, 0.05][index]
            })
            .collect::<Vec<_>>();
        let polynomial_weights = [
            Some(1_u64),
            Some(2),
            Some(1),
            Some(3),
            Some(2),
            Some(1),
            Some(2),
            Some(1),
            Some(2),
        ];
        let mut raw_polynomial_design = Vec::new();
        for value in &polynomial_x {
            raw_polynomial_design.extend_from_slice(&[*value, value * value]);
        }
        let polynomial_matrix = Matrix::new(polynomial_x.len(), 2, raw_polynomial_design).unwrap();
        let weighted_polynomial = fit_frequency_weighted_ols(
            &polynomial_matrix,
            &polynomial_y,
            &polynomial_weights,
            true,
        )
        .unwrap();
        let mut expanded_polynomial_design = Vec::new();
        let mut expanded_polynomial_y = Vec::new();
        for row in 0..polynomial_x.len() {
            for _ in 0..polynomial_weights[row].unwrap_or(0) {
                expanded_polynomial_design
                    .extend_from_slice(&[polynomial_x[row], polynomial_x[row] * polynomial_x[row]]);
                expanded_polynomial_y.push(polynomial_y[row]);
            }
        }
        let expanded_polynomial_matrix =
            Matrix::new(expanded_polynomial_y.len(), 2, expanded_polynomial_design).unwrap();
        let expanded_polynomial =
            fit_ols(&expanded_polynomial_matrix, &expanded_polynomial_y, true).unwrap();
        assert_eq!(weighted_polynomial.nobs, expanded_polynomial_y.len());
        for (actual, expected) in weighted_polynomial
            .coefficients
            .iter()
            .zip(&expanded_polynomial.coefficients)
        {
            assert_close(*actual, *expected, 1.0e-9);
        }
        for (actual, expected) in weighted_polynomial
            .coefficient_standard_errors
            .iter()
            .zip(&expanded_polynomial.coefficient_standard_errors)
        {
            assert_close(*actual, *expected, 1.0e-9);
        }
        assert_close(weighted_polynomial.sse, expanded_polynomial.sse, 1.0e-9);
        assert_close(weighted_polynomial.tss, expanded_polynomial.tss, 1.0e-9);
    }

    #[test]
    fn weighted_run_method_matches_expanded_summary_and_ols_results() {
        let x = [1.0, 2.0, 3.0, 4.0, 5.0];
        let y = [2.0, 3.0, 5.0, 8.0, 9.0];
        let weights = [1_i64, 2, 0, 3, 1];
        let raw = Dataset::new(
            "weighted",
            "Weighted cases",
            x.len(),
            vec![
                Column::new("x", ColumnData::F64(x.iter().copied().map(Some).collect())).unwrap(),
                Column::new("y", ColumnData::F64(y.iter().copied().map(Some).collect())).unwrap(),
                Column::new(
                    "freq",
                    ColumnData::I64(weights.iter().copied().map(Some).collect()),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let mut history = DatasetHistory::new(raw);
        history
            .apply(DatasetOperation::SetWeightColumn {
                column: Some("freq".to_owned()),
            })
            .unwrap();
        let weighted_dataset = history.current_dataset();

        let mut expanded_x = Vec::new();
        let mut expanded_y = Vec::new();
        for row in 0..x.len() {
            for _ in 0..weights[row] {
                expanded_x.push(Some(x[row]));
                expanded_y.push(Some(y[row]));
            }
        }
        let expanded_dataset = Dataset::new(
            "expanded",
            "Explicitly repeated cases",
            expanded_x.len(),
            vec![
                Column::new("x", ColumnData::F64(expanded_x)).unwrap(),
                Column::new("y", ColumnData::F64(expanded_y)).unwrap(),
            ],
        )
        .unwrap();

        let mut weighted_summary_request = MethodRequest::new(
            super::DESCRIPTIVES_SUMMARY_ID,
            "weighted",
            CompatibilityProfile::Neutral,
        );
        weighted_summary_request
            .roles
            .insert("variables".to_owned(), vec!["y".to_owned()]);
        let mut expanded_summary_request = weighted_summary_request.clone();
        expanded_summary_request.dataset_id = "expanded".to_owned();
        let weighted_summary = run_method(weighted_dataset, &weighted_summary_request).unwrap();
        let expanded_summary = run_method(&expanded_dataset, &expanded_summary_request).unwrap();
        let (ResultBlock::Table(weighted_summary), ResultBlock::Table(expanded_summary)) =
            (&weighted_summary.blocks[0], &expanded_summary.blocks[0])
        else {
            panic!("summary outputs must be tables");
        };
        assert_eq!(weighted_summary.rows[0][1], expanded_summary.rows[0][1]);
        for column in [3_usize, 4, 5, 6, 7, 8, 9, 10, 11] {
            match (
                &weighted_summary.rows[0][column],
                &expanded_summary.rows[0][column],
            ) {
                (
                    super::TableCell::Number(Some(actual)),
                    super::TableCell::Number(Some(expected)),
                ) => {
                    assert_close(*actual, *expected, 1.0e-10);
                }
                (actual, expected) => assert_eq!(actual, expected),
            }
        }

        let mut weighted_ols_request =
            MethodRequest::new(super::OLS_ID, "weighted", CompatibilityProfile::Neutral);
        weighted_ols_request
            .roles
            .insert("dependent".to_owned(), vec!["y".to_owned()]);
        weighted_ols_request
            .roles
            .insert("predictors".to_owned(), vec!["x".to_owned()]);
        let mut expanded_ols_request = weighted_ols_request.clone();
        expanded_ols_request.dataset_id = "expanded".to_owned();
        let weighted_ols = run_method(weighted_dataset, &weighted_ols_request).unwrap();
        let expanded_ols = run_method(&expanded_dataset, &expanded_ols_request).unwrap();
        let (ResultBlock::Table(weighted_coefficients), ResultBlock::Table(expanded_coefficients)) =
            (&weighted_ols.blocks[0], &expanded_ols.blocks[0])
        else {
            panic!("OLS coefficient outputs must be tables");
        };
        for (weighted_row, expanded_row) in weighted_coefficients
            .rows
            .iter()
            .zip(&expanded_coefficients.rows)
        {
            for column in [1_usize, 2] {
                match (&weighted_row[column], &expanded_row[column]) {
                    (
                        super::TableCell::Number(Some(actual)),
                        super::TableCell::Number(Some(expected)),
                    ) => {
                        assert_close(*actual, *expected, 1.0e-10);
                    }
                    (actual, expected) => assert_eq!(actual, expected),
                }
            }
        }
        let (ResultBlock::Table(weighted_fit), ResultBlock::Table(expanded_fit)) =
            (&weighted_ols.blocks[1], &expanded_ols.blocks[1])
        else {
            panic!("OLS fit outputs must be tables");
        };
        assert_eq!(weighted_fit.rows[0][1], expanded_fit.rows[0][1]);
        assert_eq!(weighted_fit.rows[1][1], expanded_fit.rows[1][1]);
        for row in 2..weighted_fit.rows.len() {
            match (&weighted_fit.rows[row][1], &expanded_fit.rows[row][1]) {
                (
                    super::TableCell::Number(Some(actual)),
                    super::TableCell::Number(Some(expected)),
                ) => {
                    assert_close(*actual, *expected, 1.0e-10);
                }
                (actual, expected) => assert_eq!(actual, expected),
            }
        }
        let mut unsupported_weighting =
            MethodRequest::new(LILLIEFORS_ID, "weighted", CompatibilityProfile::Neutral);
        unsupported_weighting
            .roles
            .insert("variables".to_owned(), vec!["y".to_owned()]);
        assert!(matches!(
            run_method(weighted_dataset, &unsupported_weighting),
            Err(EngineError::InvalidRequest(_))
        ));
    }

    #[test]
    fn engine_dispatches_summary_to_a_contract_table() {
        let column = Column::new(
            "score",
            ColumnData::F64(vec![Some(1.0), Some(2.0), Some(3.0)]),
        )
        .unwrap();
        let dataset = Dataset::new("d1", "Demo", 3, vec![column]).unwrap();
        let mut request = MethodRequest::new(
            super::DESCRIPTIVES_SUMMARY_ID,
            "d1",
            CompatibilityProfile::Neutral,
        );
        request
            .roles
            .insert("variables".to_owned(), vec!["score".to_owned()]);
        request.seed = 44;

        let result = run_method(&dataset, &request).unwrap();
        assert_eq!(result.contract, "1.0");
        assert_eq!(result.seed, 44);
        assert_eq!(result.blocks.len(), 1);
        match &result.blocks[0] {
            ResultBlock::Table(table) => {
                assert_eq!(table.id, "descriptives.summary");
                assert_eq!(table.rows.len(), 1);
                assert_eq!(table.rows[0][1], super::TableCell::Integer(3));
                assert_eq!(table.rows[0][3], super::TableCell::Number(Some(2.0)));
                assert_eq!(table.columns.len(), 18);
                assert_eq!(table.rows[0].len(), table.columns.len());
                assert_eq!(table.columns[12].key, "skewness");
                assert_eq!(table.columns[13].key, "excess_kurtosis");
                assert_eq!(table.columns[16].key, "mean_ci_95_lower");
                assert_eq!(table.columns[17].key, "mean_ci_95_upper");
            }
            ResultBlock::Chart(_) => panic!("summary dispatch returns a table"),
        }
        assert_eq!(result.references.len(), 1);
        assert!(!result.references[0].verified);
    }

    #[test]
    fn explore_dispatch_returns_summary_histogram_and_normal_qq_chart() {
        let column = Column::new(
            "score",
            ColumnData::F64(vec![
                Some(1.0),
                Some(2.0),
                Some(3.0),
                Some(4.0),
                Some(5.0),
                None,
            ]),
        )
        .unwrap();
        let dataset = Dataset::new("explore", "Explore demo", 6, vec![column]).unwrap();
        let mut request = MethodRequest::new(
            super::DESCRIPTIVES_EXPLORE_ID,
            "explore",
            CompatibilityProfile::Neutral,
        );
        request
            .roles
            .insert("variables".to_owned(), vec!["score".to_owned()]);

        let result = run_method(&dataset, &request).unwrap();
        assert_eq!(result.method_id, super::DESCRIPTIVES_EXPLORE_ID);
        assert_eq!(result.blocks.len(), 3);
        assert_eq!(
            result.options_effective.get("histogram_bins"),
            Some(&MethodOptionValue::Integer(8))
        );
        assert_eq!(result.references.len(), 1);
        assert!(result
            .references
            .iter()
            .all(|reference| !reference.verified));
        match &result.blocks[0] {
            ResultBlock::Table(table) => {
                assert_eq!(table.id, "descriptives.explore");
                assert_eq!(table.columns[13].key, "kurtosis");
                assert_eq!(table.columns[14].key, "skewness_standard_error");
                assert_eq!(table.columns[15].key, "kurtosis_standard_error");
                assert_eq!(table.columns[16].key, "mean_ci95_low");
                assert_eq!(table.columns[17].key, "mean_ci95_high");
                assert_eq!(table.rows[0][1], super::TableCell::Integer(5));
                assert_eq!(table.rows[0][2], super::TableCell::Integer(1));
            }
            ResultBlock::Chart(_) => panic!("explore starts with a summary table"),
        }
        match &result.blocks[1] {
            ResultBlock::Chart(chart) => {
                assert_eq!(chart.chart_kind, "generic");
                assert_eq!(chart.id, "descriptives.explore.histogram.0");
                assert_eq!(chart.series[0].kind, "bars");
                assert_eq!(
                    chart.series[0].y,
                    vec![1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 1.0]
                );
                assert_eq!(chart.series[0].x.len(), 8);
                assert_eq!(chart.series[0].x.len(), chart.series[0].y.len());
                assert_eq!(chart.series[0].lo.len(), 0);
                assert_eq!(chart.series[0].hi.len(), 0);
            }
            ResultBlock::Table(_) => panic!("second explore block is a histogram chart"),
        }
        match &result.blocks[2] {
            ResultBlock::Chart(chart) => {
                assert_eq!(chart.chart_kind, "qq");
                assert_eq!(chart.series.len(), 2);
                assert_eq!(chart.series[0].kind, "points");
                assert_eq!(chart.series[1].kind, "line");
                assert_eq!(chart.series[0].x.len(), 5);
                assert_eq!(chart.series[0].y, vec![1.0, 2.0, 3.0, 4.0, 5.0]);
                assert!(chart.series[0].x.iter().all(|value| value.is_finite()));
                assert_close(chart.series[0].x[0], -1.281_551_565_544_600_4, 2.0e-8);
                assert_close(chart.series[0].x[4], 1.281_551_565_544_600_4, 2.0e-8);
            }
            ResultBlock::Table(_) => panic!("third explore block is a Q-Q chart"),
        }

        for bins in [0, 65] {
            let mut invalid = request.clone();
            invalid.options.insert(
                "histogram_bins".to_owned(),
                MethodOptionValue::Integer(bins),
            );
            assert!(matches!(
                run_method(&dataset, &invalid),
                Err(EngineError::InvalidRequest(_))
            ));
        }
    }

    #[test]
    fn explore_histogram_and_qq_respect_frequency_case_weights_without_expansion() {
        let values = [1.0, 3.0, 5.0];
        let weights = [2_i64, 1, 2];
        let raw = Dataset::new(
            "weighted.explore",
            "Weighted explore",
            values.len(),
            vec![
                Column::new(
                    "x",
                    ColumnData::F64(values.iter().copied().map(Some).collect()),
                )
                .unwrap(),
                Column::new(
                    "freq",
                    ColumnData::I64(weights.iter().copied().map(Some).collect()),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let mut history = DatasetHistory::new(raw);
        history
            .apply(DatasetOperation::SetWeightColumn {
                column: Some("freq".to_owned()),
            })
            .unwrap();
        let weighted_dataset = history.current_dataset();
        let expanded_dataset = Dataset::new(
            "expanded.explore",
            "Expanded explore",
            5,
            vec![Column::new(
                "x",
                ColumnData::F64(vec![Some(1.0), Some(1.0), Some(3.0), Some(5.0), Some(5.0)]),
            )
            .unwrap()],
        )
        .unwrap();
        let mut weighted_request = MethodRequest::new(
            super::DESCRIPTIVES_EXPLORE_ID,
            "weighted.explore",
            CompatibilityProfile::Neutral,
        );
        weighted_request
            .roles
            .insert("variables".to_owned(), vec!["x".to_owned()]);
        let mut expanded_request = weighted_request.clone();
        expanded_request.dataset_id = "expanded.explore".to_owned();

        let weighted = run_method(weighted_dataset, &weighted_request).unwrap();
        let expanded = run_method(&expanded_dataset, &expanded_request).unwrap();
        let (ResultBlock::Chart(weighted_histogram), ResultBlock::Chart(expanded_histogram)) =
            (&weighted.blocks[1], &expanded.blocks[1])
        else {
            panic!("explore outputs a histogram chart at block 1");
        };
        assert_eq!(
            weighted_histogram.series[0].y,
            expanded_histogram.series[0].y
        );
        let (ResultBlock::Chart(weighted_qq), ResultBlock::Chart(expanded_qq)) =
            (&weighted.blocks[2], &expanded.blocks[2])
        else {
            panic!("explore outputs a Q-Q chart at block 2");
        };
        assert_eq!(weighted_qq.series[0].x, expanded_qq.series[0].x);
        assert_eq!(weighted_qq.series[0].y, expanded_qq.series[0].y);
    }

    #[test]
    fn crosstabs_dispatch_returns_counts_expected_cells_and_association() {
        let rows = Column::new(
            "group",
            ColumnData::Str(vec![
                Some("A".into()),
                Some("A".into()),
                Some("B".into()),
                Some("B".into()),
            ]),
        )
        .unwrap();
        let columns = Column::new(
            "outcome",
            ColumnData::Str(vec![
                Some("yes".into()),
                Some("yes".into()),
                Some("no".into()),
                Some("no".into()),
            ]),
        )
        .unwrap();
        let dataset = Dataset::new("crosstab", "Crosstab", 4, vec![rows, columns]).unwrap();
        let mut request = MethodRequest::new(
            super::CROSSTABS_ASSOCIATION_ID,
            "crosstab",
            CompatibilityProfile::Neutral,
        );
        request.roles.insert("rows".into(), vec!["group".into()]);
        request
            .roles
            .insert("columns".into(), vec!["outcome".into()]);
        let result = run_method(&dataset, &request).unwrap();
        assert_eq!(result.blocks.len(), 3);
        let ResultBlock::Table(counts) = &result.blocks[0] else {
            panic!("counts table expected")
        };
        assert_eq!(counts.id, "crosstabs.counts");
        assert_eq!(counts.rows[0][2], super::TableCell::Number(Some(2.0)));
        assert_eq!(counts.rows[1][1], super::TableCell::Number(Some(2.0)));
        let ResultBlock::Table(details) = &result.blocks[1] else {
            panic!("detail table expected")
        };
        assert_eq!(details.rows.len(), 4);
        assert_eq!(details.rows[0][3], super::TableCell::Number(Some(1.0)));
        let ResultBlock::Table(stats) = &result.blocks[2] else {
            panic!("statistics table expected")
        };
        assert_eq!(stats.id, "crosstabs.association");
        assert_eq!(stats.rows[0][1], super::TableCell::Number(Some(4.0)));
        assert_eq!(stats.rows[0][2], super::TableCell::Integer(1));
        assert_close(
            match stats.rows[0][3] {
                super::TableCell::Number(Some(v)) => v,
                _ => panic!("chi-square p-value expected"),
            },
            0.04550026389635844,
            1.0e-12,
        );
        assert_close(
            match stats.rows[1][3] {
                super::TableCell::Number(Some(v)) => v,
                _ => panic!("Fisher p-value expected"),
            },
            1.0 / 3.0,
            1.0e-10,
        );
        assert_close(
            match stats.rows[2][1] {
                super::TableCell::Number(Some(v)) => v,
                _ => panic!("Cramer's V expected"),
            },
            1.0,
            1.0e-12,
        );
    }

    #[test]
    fn engine_dispatches_mcnemar_and_cochran_q_with_catalog_defaults() {
        let dataset = Dataset::new(
            "paired.binary.dispatch",
            "Paired binary data",
            8,
            vec![
                Column::new(
                    "before",
                    ColumnData::Bool(vec![
                        Some(false),
                        Some(false),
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
                    "after",
                    ColumnData::Bool(vec![
                        Some(false),
                        Some(true),
                        Some(true),
                        Some(false),
                        Some(false),
                        Some(false),
                        Some(true),
                        Some(true),
                    ]),
                )
                .unwrap(),
                Column::new(
                    "followup",
                    ColumnData::Bool(vec![
                        Some(false),
                        Some(false),
                        Some(true),
                        Some(true),
                        Some(false),
                        Some(true),
                        Some(false),
                        Some(true),
                    ]),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let mut mcnemar = MethodRequest::new(
            MCNEMAR_ID,
            dataset.dataset_id(),
            CompatibilityProfile::Neutral,
        );
        mcnemar
            .roles
            .insert("first".to_owned(), vec!["before".to_owned()]);
        mcnemar
            .roles
            .insert("second".to_owned(), vec!["after".to_owned()]);
        let mcnemar_result = run_method(&dataset, &mcnemar).unwrap();
        assert_eq!(mcnemar_result.blocks.len(), 2);
        assert_eq!(mcnemar_result.method_id, MCNEMAR_ID);
        assert_eq!(
            mcnemar_result.options_effective.get("continuity"),
            Some(&MethodOptionValue::Boolean(true))
        );

        let mut cochran = MethodRequest::new(
            COCHRAN_Q_ID,
            dataset.dataset_id(),
            CompatibilityProfile::Neutral,
        );
        cochran.roles.insert(
            "variables".to_owned(),
            vec![
                "before".to_owned(),
                "after".to_owned(),
                "followup".to_owned(),
            ],
        );
        let cochran_result = run_method(&dataset, &cochran).unwrap();
        assert_eq!(cochran_result.blocks.len(), 2);
        assert_eq!(cochran_result.method_id, COCHRAN_Q_ID);
    }

    #[test]
    fn mantel_haenszel_matches_published_r_reference_example() {
        // Agresti's penicillin/rabbits table reproduced in R's stats::mantelhaen.test docs.
        let strata = [
            (0, 6, 0, 5),
            (3, 3, 0, 6),
            (6, 0, 2, 4),
            (5, 1, 6, 0),
            (2, 0, 5, 0),
        ];
        let (mut rows, mut columns, mut groups) = (Vec::new(), Vec::new(), Vec::new());
        for (group, (a, b, c, d)) in strata.into_iter().enumerate() {
            for (r, col, count) in [(0, 0, a), (0, 1, b), (1, 0, c), (1, 1, d)] {
                for _ in 0..count {
                    rows.push(Some(r as i64));
                    columns.push(Some(col as i64));
                    groups.push(Some(group as i64));
                }
            }
        }
        let dataset = Dataset::new(
            "mh.reference",
            "Mantel-Haenszel reference",
            rows.len(),
            vec![
                Column::new("exposure", ColumnData::I64(rows))
                    .unwrap()
                    .with_measure(stat_data::Measure::Nominal),
                Column::new("outcome", ColumnData::I64(columns))
                    .unwrap()
                    .with_measure(stat_data::Measure::Nominal),
                Column::new("site", ColumnData::I64(groups))
                    .unwrap()
                    .with_measure(stat_data::Measure::Nominal),
            ],
        )
        .unwrap();
        let mut request = MethodRequest::new(
            MANTEL_HAENSZEL_ID,
            dataset.dataset_id(),
            CompatibilityProfile::Neutral,
        );
        request.roles.insert("rows".into(), vec!["exposure".into()]);
        request
            .roles
            .insert("columns".into(), vec!["outcome".into()]);
        request.roles.insert("strata".into(), vec!["site".into()]);
        let result = run_method(&dataset, &request).unwrap();
        assert_eq!(result.blocks.len(), 2);
        let ResultBlock::Table(summary) = &result.blocks[1] else {
            panic!("summary table expected")
        };
        assert_eq!(summary.rows[0][0], super::TableCell::Integer(54));
        assert_close(number_cell(&summary.rows[0][3]), 3.928571428571429, 1.0e-12);
        assert_close(
            number_cell(&summary.rows[0][5]),
            0.0474722551429182,
            1.0e-10,
        );
        assert_close(number_cell(&summary.rows[0][6]), 7.0, 1.0e-12);

        request
            .options
            .insert("continuity".into(), MethodOptionValue::Boolean(false));
        let uncorrected = run_method(&dataset, &request).unwrap();
        let ResultBlock::Table(summary) = &uncorrected.blocks[1] else {
            panic!("summary table expected")
        };
        assert_close(
            number_cell(&summary.rows[0][3]),
            5.6571428571428575,
            1.0e-12,
        );
        assert_close(
            number_cell(&summary.rows[0][5]),
            0.017384420352066183,
            1.0e-10,
        );
    }

    #[test]
    fn cohens_kappa_matches_two_by_two_example_and_checks_weighted_inputs() {
        // Construct the paired ratings explicitly so the 2×2 table is
        // [[40, 10], [5, 45]].
        let mut first = Vec::new();
        let mut second = Vec::new();
        for (a, b, count) in [(0_i64, 0_i64, 40), (0, 1, 10), (1, 0, 5), (1, 1, 45)] {
            for _ in 0..count {
                first.push(Some(a));
                second.push(Some(b));
            }
        }
        let nominal_dataset = Dataset::new(
            "kappa.nominal",
            "Nominal ratings",
            first.len(),
            vec![
                Column::new("rater_a", ColumnData::I64(first.clone()))
                    .unwrap()
                    .with_measure(stat_data::Measure::Nominal),
                Column::new("rater_b", ColumnData::I64(second.clone()))
                    .unwrap()
                    .with_measure(stat_data::Measure::Nominal),
            ],
        )
        .unwrap();
        let mut request = MethodRequest::new(
            COHENS_KAPPA_ID,
            nominal_dataset.dataset_id(),
            CompatibilityProfile::Neutral,
        );
        request.roles.insert("first".into(), vec!["rater_a".into()]);
        request
            .roles
            .insert("second".into(), vec!["rater_b".into()]);
        let result = run_method(&nominal_dataset, &request).unwrap();
        assert_eq!(result.blocks.len(), 2);
        let ResultBlock::Table(summary) = &result.blocks[1] else {
            panic!("kappa summary expected")
        };
        assert_eq!(summary.rows[0][0], super::TableCell::Integer(100));
        assert_close(number_cell(&summary.rows[0][1]), 0.85, 1.0e-12);
        assert_close(number_cell(&summary.rows[0][2]), 0.50, 1.0e-12);
        assert_close(number_cell(&summary.rows[0][3]), 0.70, 1.0e-12);
        request.options.insert(
            "weighting".into(),
            MethodOptionValue::String("linear".into()),
        );
        assert!(matches!(
            run_method(&nominal_dataset, &request),
            Err(EngineError::InvalidRequest(_))
        ));

        let ordinal_dataset = Dataset::new(
            "kappa.ordinal",
            "Ordinal ratings",
            first.len(),
            vec![
                Column::new("rater_a", ColumnData::I64(first))
                    .unwrap()
                    .with_measure(stat_data::Measure::Ordinal),
                Column::new("rater_b", ColumnData::I64(second))
                    .unwrap()
                    .with_measure(stat_data::Measure::Ordinal),
            ],
        )
        .unwrap();
        let mut ordinal_request = MethodRequest::new(
            COHENS_KAPPA_ID,
            ordinal_dataset.dataset_id(),
            CompatibilityProfile::Neutral,
        );
        ordinal_request
            .roles
            .insert("first".into(), vec!["rater_a".into()]);
        ordinal_request
            .roles
            .insert("second".into(), vec!["rater_b".into()]);
        ordinal_request.options.insert(
            "weighting".into(),
            MethodOptionValue::String("quadratic".into()),
        );
        let weighted = run_method(&ordinal_dataset, &ordinal_request).unwrap();
        let ResultBlock::Table(summary) = &weighted.blocks[1] else {
            panic!("weighted kappa summary expected")
        };
        assert_close(number_cell(&summary.rows[0][3]), 0.70, 1.0e-12);
        assert_eq!(
            summary.rows[0][4],
            super::TableCell::Text("quadratic".into())
        );
    }

    #[test]
    fn crosstabs_excludes_missing_cases_and_rejects_scale_measures() {
        let rows = Column::new(
            "group",
            ColumnData::I64(vec![Some(1), Some(1), Some(2), Some(2), None]),
        )
        .unwrap()
        .with_measure(stat_data::Measure::Nominal);
        let columns = Column::new(
            "outcome",
            ColumnData::Bool(vec![
                Some(true),
                Some(false),
                Some(true),
                Some(false),
                Some(true),
            ]),
        )
        .unwrap();
        let dataset = Dataset::new("crosstab-missing", "Crosstab", 5, vec![rows, columns]).unwrap();
        let mut request = MethodRequest::new(
            super::CROSSTABS_ASSOCIATION_ID,
            "crosstab-missing",
            CompatibilityProfile::Neutral,
        );
        request.roles.insert("rows".into(), vec!["group".into()]);
        request
            .roles
            .insert("columns".into(), vec!["outcome".into()]);
        let result = run_method(&dataset, &request).unwrap();
        assert!(result
            .warnings
            .iter()
            .any(|warning| warning.code == "W_LISTWISE_DELETION"));
        let scale_rows = Column::new(
            "group",
            ColumnData::I64(vec![Some(1), Some(1), Some(2), Some(2)]),
        )
        .unwrap();
        let scale_dataset = Dataset::new(
            "crosstab-scale",
            "Crosstab",
            4,
            vec![
                scale_rows,
                Column::new(
                    "outcome",
                    ColumnData::Bool(vec![Some(true), Some(false), Some(true), Some(false)]),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let mut invalid = MethodRequest::new(
            super::CROSSTABS_ASSOCIATION_ID,
            "crosstab-scale",
            CompatibilityProfile::Neutral,
        );
        invalid.roles.insert("rows".into(), vec!["group".into()]);
        invalid
            .roles
            .insert("columns".into(), vec!["outcome".into()]);
        assert!(matches!(
            run_method(&scale_dataset, &invalid),
            Err(EngineError::InvalidRequest(_))
        ));
    }

    #[test]
    fn levene_runs_median_and_mean_centered_tests_and_omits_missing_rows() {
        let values = Column::new(
            "score",
            ColumnData::F64(vec![
                Some(1.0),
                Some(2.0),
                Some(3.0),
                Some(4.0),
                Some(1.0),
                Some(2.0),
                Some(5.0),
                Some(8.0),
                None,
            ]),
        )
        .unwrap();
        let groups = Column::new(
            "group",
            ColumnData::Str(vec![
                Some("a".into()),
                Some("a".into()),
                Some("a".into()),
                Some("a".into()),
                Some("b".into()),
                Some("b".into()),
                Some("b".into()),
                Some("b".into()),
                Some("b".into()),
            ]),
        )
        .unwrap()
        .with_measure(stat_data::Measure::Nominal);
        let dataset = Dataset::new("levene", "Levene fixture", 9, vec![values, groups]).unwrap();
        let mut request =
            MethodRequest::new(super::LEVENE_ID, "levene", CompatibilityProfile::Neutral);
        request
            .roles
            .insert("variables".into(), vec!["score".into()]);
        request.roles.insert("groups".into(), vec!["group".into()]);
        let median = run_method(&dataset, &request).unwrap();
        assert_eq!(median.references.len(), 2);
        assert_eq!(median.warnings.len(), 1);
        let ResultBlock::Table(median_table) = &median.blocks[0] else {
            panic!("Levene output should be a table");
        };
        assert_eq!(median_table.id, "assumptions.levene");
        assert_eq!(median_table.rows[0][1], super::TableCell::Integer(2));
        assert_eq!(median_table.rows[0][2], super::TableCell::Number(Some(8.0)));
        assert_eq!(median_table.rows[0][3], super::TableCell::Integer(1));
        let median_f = number_cell(&median_table.rows[0][4]);
        let median_p = number_cell(&median_table.rows[0][7]);
        assert!(median_f > 0.0 && median_f.is_finite());
        assert!(median_p > 0.0 && median_p < 1.0);
        assert_eq!(median_table.rows[0][5], super::TableCell::Number(Some(1.0)));
        assert_eq!(median_table.rows[0][6], super::TableCell::Number(Some(6.0)));

        request
            .options
            .insert("na_action".into(), MethodOptionValue::String("fail".into()));
        assert!(matches!(
            run_method(&dataset, &request),
            Err(EngineError::InvalidRequest(_))
        ));
        request.options.remove("na_action");
        request
            .options
            .insert("center".into(), MethodOptionValue::String("mean".into()));
        let mean = run_method(&dataset, &request).unwrap();
        let ResultBlock::Table(mean_table) = &mean.blocks[0] else {
            panic!("Levene output should be a table");
        };
        assert!(number_cell(&mean_table.rows[0][4]).is_finite());
        assert_ne!(number_cell(&mean_table.rows[0][4]), median_f);

        request
            .options
            .insert("center".into(), MethodOptionValue::String("invalid".into()));
        assert!(matches!(
            run_method(&dataset, &request),
            Err(EngineError::InvalidRequest(_))
        ));

        let separated = Dataset::new(
            "levene-separated",
            "Zero within-group deviation variation",
            4,
            vec![
                Column::new(
                    "score",
                    ColumnData::F64(vec![Some(1.0), Some(3.0), Some(4.0), Some(8.0)]),
                )
                .unwrap(),
                Column::new(
                    "group",
                    ColumnData::Str(vec![
                        Some("a".into()),
                        Some("a".into()),
                        Some("b".into()),
                        Some("b".into()),
                    ]),
                )
                .unwrap()
                .with_measure(stat_data::Measure::Nominal),
            ],
        )
        .unwrap();
        let mut separated_request = MethodRequest::new(
            super::LEVENE_ID,
            "levene-separated",
            CompatibilityProfile::Neutral,
        );
        separated_request
            .roles
            .insert("variables".into(), vec!["score".into()]);
        separated_request
            .roles
            .insert("groups".into(), vec!["group".into()]);
        let separated_result = run_method(&separated, &separated_request).unwrap();
        let ResultBlock::Table(separated_table) = &separated_result.blocks[0] else {
            panic!("Levene output should be a table");
        };
        assert_eq!(separated_table.rows[0][4], super::TableCell::Number(None));
        assert_eq!(
            separated_table.rows[0][7],
            super::TableCell::Number(Some(0.0))
        );
    }

    #[test]
    fn frequency_weighted_levene_matches_explicit_replication() {
        let values = [1.0, 2.0, 3.0, 4.0, 1.0, 2.0, 5.0, 8.0];
        let groups = ["a", "a", "a", "a", "b", "b", "b", "b"];
        let weights = [1_i64, 2, 1, 1, 2, 1, 1, 2];
        let weighted_raw = Dataset::new(
            "levene-weighted",
            "Weighted Levene sample",
            values.len(),
            vec![
                Column::new(
                    "value",
                    ColumnData::F64(values.iter().copied().map(Some).collect()),
                )
                .unwrap(),
                Column::new(
                    "group",
                    ColumnData::Str(
                        groups
                            .iter()
                            .map(|value| Some((*value).to_owned()))
                            .collect(),
                    ),
                )
                .unwrap()
                .with_measure(stat_data::Measure::Nominal),
                Column::new(
                    "freq",
                    ColumnData::I64(weights.iter().copied().map(Some).collect()),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let mut history = DatasetHistory::new(weighted_raw);
        history
            .apply(DatasetOperation::SetWeightColumn {
                column: Some("freq".to_owned()),
            })
            .unwrap();
        let weighted_dataset = history.current_dataset();

        let mut expanded_values = Vec::new();
        let mut expanded_groups = Vec::new();
        for index in 0..values.len() {
            for _ in 0..weights[index] {
                expanded_values.push(Some(values[index]));
                expanded_groups.push(Some(groups[index].to_owned()));
            }
        }
        let expanded_dataset = Dataset::new(
            "levene-expanded",
            "Explicitly replicated Levene sample",
            expanded_values.len(),
            vec![
                Column::new("value", ColumnData::F64(expanded_values)).unwrap(),
                Column::new("group", ColumnData::Str(expanded_groups))
                    .unwrap()
                    .with_measure(stat_data::Measure::Nominal),
            ],
        )
        .unwrap();
        let mut weighted_request = MethodRequest::new(
            super::LEVENE_ID,
            "levene-weighted",
            CompatibilityProfile::Neutral,
        );
        weighted_request
            .roles
            .insert("variables".into(), vec!["value".into()]);
        weighted_request
            .roles
            .insert("groups".into(), vec!["group".into()]);
        let mut expanded_request = weighted_request.clone();
        expanded_request.dataset_id = "levene-expanded".to_owned();
        let weighted = run_method(weighted_dataset, &weighted_request).unwrap();
        let expanded = run_method(&expanded_dataset, &expanded_request).unwrap();
        let (ResultBlock::Table(weighted_table), ResultBlock::Table(expanded_table)) =
            (&weighted.blocks[0], &expanded.blocks[0])
        else {
            panic!("Levene output should be a table");
        };
        assert_eq!(weighted_table.rows[0][2], expanded_table.rows[0][2]);
        assert_close(
            number_cell(&weighted_table.rows[0][4]),
            number_cell(&expanded_table.rows[0][4]),
            1.0e-12,
        );
        assert_close(
            number_cell(&weighted_table.rows[0][7]),
            number_cell(&expanded_table.rows[0][7]),
            1.0e-12,
        );
    }

    #[test]
    fn independent_t_test_matches_all_saved_welch_reference_values() {
        let expected_t = [
            1.6682739212691324,
            1.6980645270060815,
            1.7278551327430303,
            1.757645738479979,
            1.7874363442169279,
            1.8172269499538765,
            1.8470175556908255,
            1.876808161427774,
            1.906598767164723,
            1.936389372901672,
            1.9661799786386205,
            1.9959705843755695,
        ];
        let expected_df = 13.306979997469542;
        let expected_p = [
            0.11860832667242402,
            0.11274353465590593,
            0.1071351196128754,
            0.1017745514870726,
            0.09665337803774163,
            0.0917632417122892,
            0.0870958950171882,
            0.08264321442681835,
            0.07839721287543087,
            0.07435005088211175,
            0.07049404636252687,
            0.06682168318440948,
        ];
        let expected_low = [
            -0.8174380511905863,
            -0.7674380511905858,
            -0.7174380511905853,
            -0.6674380511905852,
            -0.6174380511905851,
            -0.5674380511905863,
            -0.5174380511905858,
            -0.46743805119058557,
            -0.41743805119058514,
            -0.3674380511905851,
            -0.3174380511905862,
            -0.2674380511905858,
        ];
        let expected_high = [
            6.417438051190586,
            6.467438051190586,
            6.517438051190586,
            6.567438051190585,
            6.617438051190585,
            6.667438051190586,
            6.7174380511905865,
            6.767438051190586,
            6.817438051190585,
            6.867438051190586,
            6.917438051190586,
            6.9674380511905865,
        ];
        let a_base = [4.0, 5.0, 6.0, 8.0, 10.0, 11.0, 13.0, 14.0];
        let b_base = [2.0, 3.0, 5.0, 6.0, 6.0, 7.0, 9.0, 11.0];
        for index in 0..12 {
            let i = (index + 1) as f64;
            let a = a_base.map(|value| Some(value + i / 10.0));
            let b = b_base.map(|value| Some(value + i / 20.0));
            let dataset = Dataset::new(
                "independent-t-reference",
                "Welch two-sample t R reference",
                a.len(),
                vec![
                    Column::new("a", ColumnData::F64(a.to_vec())).unwrap(),
                    Column::new("b", ColumnData::F64(b.to_vec())).unwrap(),
                ],
            )
            .unwrap();
            let mut request = MethodRequest::new(
                super::TTEST_INDEPENDENT_ID,
                "independent-t-reference",
                CompatibilityProfile::Neutral,
            );
            request.roles.insert("group_a".into(), vec!["a".into()]);
            request.roles.insert("group_b".into(), vec!["b".into()]);
            let result = run_method(&dataset, &request).unwrap();
            let ResultBlock::Table(table) = &result.blocks[0] else {
                panic!("independent t-test output should be a table");
            };
            assert_eq!(table.id, "ttest.independent");
            assert_close(number_cell(&table.rows[0][6]), 8.875 + i / 10.0, 1.0e-12);
            assert_close(number_cell(&table.rows[0][7]), 6.125 + i / 20.0, 1.0e-12);
            assert_close(number_cell(&table.rows[0][9]), expected_t[index], 1.0e-10);
            assert_close(number_cell(&table.rows[0][10]), expected_df, 1.0e-10);
            assert_close(number_cell(&table.rows[0][11]), expected_p[index], 1.0e-10);
            assert_close(
                number_cell(&table.rows[0][12]),
                expected_low[index],
                1.0e-10,
            );
            assert_close(
                number_cell(&table.rows[0][13]),
                expected_high[index],
                1.0e-10,
            );
        }
    }

    #[test]
    fn independent_t_test_supports_pooled_variance_and_missing_policy() {
        let dataset = Dataset::new(
            "independent-t-edge",
            "Independent t edge cases",
            5,
            vec![
                Column::new(
                    "a",
                    ColumnData::F64(vec![Some(1.0), Some(2.0), Some(3.0), Some(4.0), None]),
                )
                .unwrap(),
                Column::new(
                    "b",
                    ColumnData::F64(vec![Some(2.0), Some(4.0), Some(5.0), Some(7.0), Some(8.0)]),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let mut request = MethodRequest::new(
            super::TTEST_INDEPENDENT_ID,
            "independent-t-edge",
            CompatibilityProfile::Neutral,
        );
        request.roles.insert("group_a".into(), vec!["a".into()]);
        request.roles.insert("group_b".into(), vec!["b".into()]);
        request
            .options
            .insert("na_action".into(), MethodOptionValue::String("fail".into()));
        assert!(matches!(
            run_method(&dataset, &request),
            Err(EngineError::InvalidRequest(_))
        ));
        request
            .options
            .insert("na_action".into(), MethodOptionValue::String("omit".into()));
        request
            .options
            .insert("var_equal".into(), MethodOptionValue::Boolean(true));
        let result = run_method(&dataset, &request).unwrap();
        let ResultBlock::Table(table) = &result.blocks[0] else {
            panic!("table expected")
        };
        assert_eq!(table.rows[0][2], super::TableCell::Number(Some(4.0)));
        assert_eq!(table.rows[0][3], super::TableCell::Number(Some(5.0)));
        assert_eq!(table.rows[0][4], super::TableCell::Integer(1));
        assert_eq!(table.rows[0][10], super::TableCell::Number(Some(7.0)));
        assert!(matches!(
            table.rows[0][11],
            super::TableCell::Number(Some(_))
        ));
    }

    #[test]
    fn paired_t_test_matches_all_saved_base_r_reference_fixtures() {
        let expected_statistic = [
            6.7981421610691015,
            6.919537556802479,
            7.0409329525358535,
            7.162328348269231,
            7.283723744002608,
            7.4051191397359855,
            7.526514535469363,
            7.647909931202737,
            7.769305326936115,
            7.890700722669492,
            8.01209611840287,
            8.133491514136248,
        ];
        let expected_p = [
            0.0002536344595497561,
            0.00022730755518445957,
            0.0002040152418751714,
            0.00018337505173163354,
            0.00016505658198016918,
            0.000148773916611289,
            0.00013427921745599883,
            0.00012135729479546062,
            0.00010982099984071217,
            0.0000995073079682562,
            0.0000902739834979241,
            0.00008199673489280409,
        ];
        let expected_low = [
            1.8260651002010582,
            1.8760651002010584,
            1.9260651002010585,
            1.976065100201058,
            2.0260651002010586,
            2.076065100201058,
            2.126065100201058,
            2.1760651002010585,
            2.2260651002010583,
            2.2760651002010586,
            2.326065100201058,
            2.376065100201058,
        ];
        let expected_high = [
            3.7739348997989417,
            3.823934899798941,
            3.8739348997989422,
            3.9239348997989425,
            3.973934899798942,
            4.023934899798942,
            4.073934899798941,
            4.123934899798942,
            4.173934899798942,
            4.223934899798942,
            4.273934899798941,
            4.3239348997989415,
        ];
        let first_base = [4.0, 5.0, 6.0, 8.0, 10.0, 11.0, 13.0, 14.0];
        let second_base = [2.0, 3.0, 5.0, 6.0, 6.0, 7.0, 9.0, 11.0];
        for index in 0..12 {
            let shift = (index + 1) as f64;
            let first = first_base.map(|value| Some(value + shift / 10.0));
            let second = second_base.map(|value| Some(value + shift / 20.0));
            let dataset = Dataset::new(
                "paired-t-reference",
                "Paired t-test R reference",
                first.len(),
                vec![
                    Column::new("a", ColumnData::F64(first.to_vec())).unwrap(),
                    Column::new("b", ColumnData::F64(second.to_vec())).unwrap(),
                ],
            )
            .unwrap();
            let mut request = MethodRequest::new(
                super::TTEST_PAIRED_ID,
                "paired-t-reference",
                CompatibilityProfile::Neutral,
            );
            request.roles.insert("first".into(), vec!["a".into()]);
            request.roles.insert("second".into(), vec!["b".into()]);
            let result = run_method(&dataset, &request).unwrap();
            let ResultBlock::Table(table) = &result.blocks[0] else {
                panic!("paired t-test output should be a table");
            };
            assert_eq!(table.id, "ttest.paired");
            assert_close(
                number_cell(&table.rows[0][4]),
                8.875 + shift / 10.0,
                1.0e-12,
            );
            assert_close(
                number_cell(&table.rows[0][5]),
                6.125 + shift / 20.0,
                1.0e-12,
            );
            assert_close(number_cell(&table.rows[0][6]), 2.75 + shift / 20.0, 1.0e-12);
            assert_close(
                number_cell(&table.rows[0][7]),
                expected_statistic[index],
                1.0e-10,
            );
            assert_close(number_cell(&table.rows[0][8]), 7.0, 1.0e-12);
            assert_close(number_cell(&table.rows[0][9]), expected_p[index], 1.0e-10);
            assert_close(
                number_cell(&table.rows[0][10]),
                expected_low[index],
                1.0e-10,
            );
            assert_close(
                number_cell(&table.rows[0][11]),
                expected_high[index],
                1.0e-10,
            );
        }
    }

    #[test]
    fn paired_t_test_handles_complete_pairs_alternatives_and_frequency_weights() {
        let raw = Dataset::new(
            "paired-t-edge",
            "Paired t-test edge cases",
            5,
            vec![
                Column::new(
                    "before",
                    ColumnData::F64(vec![Some(3.0), Some(5.0), Some(8.0), Some(9.0), None]),
                )
                .unwrap(),
                Column::new(
                    "after",
                    ColumnData::F64(vec![Some(1.0), Some(4.0), Some(5.0), Some(6.0), Some(7.0)]),
                )
                .unwrap(),
                Column::new(
                    "freq",
                    ColumnData::I64(vec![Some(2), Some(1), Some(2), Some(1), Some(8)]),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let mut history = DatasetHistory::new(raw);
        history
            .apply(DatasetOperation::SetWeightColumn {
                column: Some("freq".into()),
            })
            .unwrap();
        let dataset = history.current_dataset();
        let mut request = MethodRequest::new(
            super::TTEST_PAIRED_ID,
            "paired-t-edge",
            CompatibilityProfile::Neutral,
        );
        request.roles.insert("first".into(), vec!["before".into()]);
        request.roles.insert("second".into(), vec!["after".into()]);
        request
            .options
            .insert("na_action".into(), MethodOptionValue::String("fail".into()));
        assert!(matches!(
            run_method(dataset, &request),
            Err(EngineError::InvalidRequest(_))
        ));
        request
            .options
            .insert("na_action".into(), MethodOptionValue::String("omit".into()));
        request.options.insert(
            "alternative".into(),
            MethodOptionValue::String("greater".into()),
        );
        let result = run_method(dataset, &request).unwrap();
        let ResultBlock::Table(table) = &result.blocks[0] else {
            panic!("table expected")
        };
        assert_eq!(table.rows[0][2], super::TableCell::Integer(6));
        assert_eq!(table.rows[0][3], super::TableCell::Integer(1));
        assert!(matches!(
            table.rows[0][10],
            super::TableCell::Number(Some(_))
        ));
        assert_eq!(table.rows[0][11], super::TableCell::Number(None));
        assert_eq!(result.warnings.len(), 1);
    }

    #[test]
    fn two_way_anova_returns_factor_interaction_and_error_tests() {
        let values = [1.0, 2.0, 5.0, 6.0, 2.0, 4.0, 10.0, 13.0];
        let factor_a = ["a1", "a1", "a1", "a1", "a2", "a2", "a2", "a2"];
        let factor_b = ["b1", "b1", "b2", "b2", "b1", "b1", "b2", "b2"];
        let dataset = Dataset::new(
            "two-way-anova-known",
            "Balanced two-way ANOVA known values",
            values.len(),
            vec![
                Column::new(
                    "value",
                    ColumnData::F64(values.into_iter().map(Some).collect()),
                )
                .unwrap(),
                Column::new(
                    "factor_a",
                    ColumnData::Str(
                        factor_a
                            .into_iter()
                            .map(|value| Some(value.to_owned()))
                            .collect(),
                    ),
                )
                .unwrap()
                .with_measure(stat_data::Measure::Nominal),
                Column::new(
                    "factor_b",
                    ColumnData::Str(
                        factor_b
                            .into_iter()
                            .map(|value| Some(value.to_owned()))
                            .collect(),
                    ),
                )
                .unwrap()
                .with_measure(stat_data::Measure::Nominal),
            ],
        )
        .unwrap();
        let mut request = MethodRequest::new(
            super::ANOVA_TWOWAY_ID,
            "two-way-anova-known",
            CompatibilityProfile::Neutral,
        );
        request
            .roles
            .insert("dependent".into(), vec!["value".into()]);
        request
            .roles
            .insert("factor_a".into(), vec!["factor_a".into()]);
        request
            .roles
            .insert("factor_b".into(), vec!["factor_b".into()]);
        let result = run_method(&dataset, &request).unwrap();
        let ResultBlock::Table(table) = &result.blocks[0] else {
            panic!("two-way ANOVA output should be a table");
        };
        assert_eq!(table.id, "anova.twoway");
        assert_eq!(table.rows.len(), 5);
        assert_eq!(
            table.rows[0][0],
            super::TableCell::Text("Factor A".to_owned())
        );
        assert_eq!(
            table.rows[1][0],
            super::TableCell::Text("Factor B".to_owned())
        );
        assert_eq!(table.rows[2][0], super::TableCell::Text("A × B".to_owned()));
        assert_eq!(table.rows[3][0], super::TableCell::Text("Error".to_owned()));
        assert_eq!(table.rows[4][0], super::TableCell::Text("Total".to_owned()));
        assert_eq!(table.rows[0][1], super::TableCell::Integer(1));
        assert_eq!(table.rows[1][1], super::TableCell::Integer(1));
        assert_eq!(table.rows[2][1], super::TableCell::Integer(1));
        assert_eq!(table.rows[3][1], super::TableCell::Integer(4));
        assert_eq!(table.rows[4][1], super::TableCell::Integer(7));
        assert_close(number_cell(&table.rows[0][2]), 28.125, 1.0e-12);
        assert_close(number_cell(&table.rows[1][2]), 78.125, 1.0e-12);
        assert_close(number_cell(&table.rows[2][2]), 10.125, 1.0e-12);
        assert_close(number_cell(&table.rows[3][2]), 7.5, 1.0e-12);
        assert_close(number_cell(&table.rows[0][4]), 15.0, 1.0e-12);
        assert_close(number_cell(&table.rows[1][4]), 41.666666666666664, 1.0e-12);
        assert_close(number_cell(&table.rows[2][4]), 5.4, 1.0e-12);
        for row in &table.rows[..3] {
            let p = number_cell(&row[5]);
            assert!(p > 0.0 && p < 1.0);
        }
    }

    #[test]
    fn two_way_anova_frequency_weights_match_replication_and_omits_balanced_missing_cells() {
        let values = [1.0, 2.0, 5.0, 6.0, 2.0, 4.0, 10.0, 13.0];
        let factor_a = ["a1", "a1", "a1", "a1", "a2", "a2", "a2", "a2"];
        let factor_b = ["b1", "b1", "b2", "b2", "b1", "b1", "b2", "b2"];
        let weights = [1_i64, 2, 2, 1, 1, 2, 2, 1];
        let raw = Dataset::new(
            "two-way-anova-weighted",
            "Weighted balanced two-way ANOVA",
            values.len(),
            vec![
                Column::new(
                    "value",
                    ColumnData::F64(values.iter().copied().map(Some).collect()),
                )
                .unwrap(),
                Column::new(
                    "factor_a",
                    ColumnData::Str(
                        factor_a
                            .iter()
                            .map(|value| Some((*value).to_owned()))
                            .collect(),
                    ),
                )
                .unwrap()
                .with_measure(stat_data::Measure::Nominal),
                Column::new(
                    "factor_b",
                    ColumnData::Str(
                        factor_b
                            .iter()
                            .map(|value| Some((*value).to_owned()))
                            .collect(),
                    ),
                )
                .unwrap()
                .with_measure(stat_data::Measure::Nominal),
                Column::new(
                    "freq",
                    ColumnData::I64(weights.iter().copied().map(Some).collect()),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let mut history = DatasetHistory::new(raw);
        history
            .apply(DatasetOperation::SetWeightColumn {
                column: Some("freq".into()),
            })
            .unwrap();
        let dataset = history.current_dataset();
        let mut request = MethodRequest::new(
            super::ANOVA_TWOWAY_ID,
            "two-way-anova-weighted",
            CompatibilityProfile::Neutral,
        );
        request
            .roles
            .insert("dependent".into(), vec!["value".into()]);
        request
            .roles
            .insert("factor_a".into(), vec!["factor_a".into()]);
        request
            .roles
            .insert("factor_b".into(), vec!["factor_b".into()]);
        let weighted_result = run_method(dataset, &request).unwrap();
        let ResultBlock::Table(weighted_table) = &weighted_result.blocks[0] else {
            panic!("table expected");
        };
        assert_eq!(weighted_table.rows[4][1], super::TableCell::Integer(11));

        let mut expanded_values = Vec::new();
        let mut expanded_a = Vec::new();
        let mut expanded_b = Vec::new();
        for index in 0..values.len() {
            for _ in 0..weights[index] {
                expanded_values.push(Some(values[index]));
                expanded_a.push(Some(factor_a[index].to_owned()));
                expanded_b.push(Some(factor_b[index].to_owned()));
            }
        }
        let expanded = Dataset::new(
            "two-way-anova-expanded",
            "Explicitly replicated two-way ANOVA",
            expanded_values.len(),
            vec![
                Column::new("value", ColumnData::F64(expanded_values)).unwrap(),
                Column::new("factor_a", ColumnData::Str(expanded_a))
                    .unwrap()
                    .with_measure(stat_data::Measure::Nominal),
                Column::new("factor_b", ColumnData::Str(expanded_b))
                    .unwrap()
                    .with_measure(stat_data::Measure::Nominal),
            ],
        )
        .unwrap();
        let mut expanded_request = MethodRequest::new(
            super::ANOVA_TWOWAY_ID,
            "two-way-anova-expanded",
            CompatibilityProfile::Neutral,
        );
        expanded_request
            .roles
            .insert("dependent".into(), vec!["value".into()]);
        expanded_request
            .roles
            .insert("factor_a".into(), vec!["factor_a".into()]);
        expanded_request
            .roles
            .insert("factor_b".into(), vec!["factor_b".into()]);
        let expanded_result = run_method(&expanded, &expanded_request).unwrap();
        let ResultBlock::Table(expanded_table) = &expanded_result.blocks[0] else {
            panic!("table expected");
        };
        for row in 0..3 {
            assert_close(
                number_cell(&weighted_table.rows[row][2]),
                number_cell(&expanded_table.rows[row][2]),
                1.0e-12,
            );
            assert_close(
                number_cell(&weighted_table.rows[row][4]),
                number_cell(&expanded_table.rows[row][4]),
                1.0e-12,
            );
            assert_close(
                number_cell(&weighted_table.rows[row][5]),
                number_cell(&expanded_table.rows[row][5]),
                1.0e-12,
            );
        }

        let missing_values = [
            Some(1.0),
            Some(2.0),
            None,
            Some(5.0),
            Some(6.0),
            None,
            Some(2.0),
            Some(4.0),
            None,
            Some(10.0),
            Some(13.0),
            None,
        ];
        let missing_a = [
            "a1", "a1", "a1", "a1", "a1", "a1", "a2", "a2", "a2", "a2", "a2", "a2",
        ];
        let missing_b = [
            "b1", "b1", "b1", "b2", "b2", "b2", "b1", "b1", "b1", "b2", "b2", "b2",
        ];
        let missing_dataset = Dataset::new(
            "two-way-anova-missing",
            "Balanced cells with incomplete cases",
            missing_values.len(),
            vec![
                Column::new("value", ColumnData::F64(missing_values.to_vec())).unwrap(),
                Column::new(
                    "factor_a",
                    ColumnData::Str(
                        missing_a
                            .iter()
                            .map(|value| Some((*value).into()))
                            .collect(),
                    ),
                )
                .unwrap()
                .with_measure(stat_data::Measure::Nominal),
                Column::new(
                    "factor_b",
                    ColumnData::Str(
                        missing_b
                            .iter()
                            .map(|value| Some((*value).into()))
                            .collect(),
                    ),
                )
                .unwrap()
                .with_measure(stat_data::Measure::Nominal),
            ],
        )
        .unwrap();
        let mut missing_request = MethodRequest::new(
            super::ANOVA_TWOWAY_ID,
            "two-way-anova-missing",
            CompatibilityProfile::Neutral,
        );
        missing_request
            .roles
            .insert("dependent".into(), vec!["value".into()]);
        missing_request
            .roles
            .insert("factor_a".into(), vec!["factor_a".into()]);
        missing_request
            .roles
            .insert("factor_b".into(), vec!["factor_b".into()]);
        assert!(matches!(
            run_method(&missing_dataset, &missing_request),
            Err(EngineError::InvalidRequest(_))
        ));
        missing_request
            .options
            .insert("na_action".into(), MethodOptionValue::String("omit".into()));
        let omitted = run_method(&missing_dataset, &missing_request).unwrap();
        let ResultBlock::Table(omitted_table) = &omitted.blocks[0] else {
            panic!("table expected");
        };
        assert_eq!(omitted_table.rows[4][1], super::TableCell::Integer(7));
        assert_eq!(omitted.warnings.len(), 1);
    }

    #[test]
    fn one_way_anova_matches_all_saved_base_r_reference_values() {
        let expected_f = [
            0.028148148148148214,
            0.11259259259259283,
            0.2533333333333336,
            0.4503703703703707,
            0.7037037037037038,
            1.013333333333334,
            1.3792592592592605,
            1.8014814814814812,
            2.2800000000000016,
            2.814814814814817,
            3.4059259259259256,
            4.053333333333336,
        ];
        let expected_p = [
            0.9723083158840076,
            0.8944473824506797,
            0.7802576338002947,
            0.6477383207689006,
            0.5140657125859002,
            0.3920672962416795,
            0.2889554491809056,
            0.20694026965775325,
            0.14478563713387477,
            0.09945539461739376,
            0.06737490670817843,
            0.04519048552836991,
        ];
        let base = [2.0, 4.0, 5.0, 6.0, 8.0];
        for index in 0..12 {
            let case = (index + 1) as f64;
            let mut values = Vec::new();
            let mut groups = Vec::new();
            for (label, shift) in [("a", 0.0), ("b", case / 5.0), ("c", case / 3.0)] {
                for value in base {
                    values.push(Some(value + shift));
                    groups.push(Some(label.to_owned()));
                }
            }
            let group_column = Column::new("group", ColumnData::Str(groups))
                .unwrap()
                .with_measure(stat_data::Measure::Nominal);
            let dataset = Dataset::new(
                "oneway-anova-reference",
                "One-way ANOVA R reference",
                values.len(),
                vec![
                    Column::new("value", ColumnData::F64(values)).unwrap(),
                    group_column,
                ],
            )
            .unwrap();
            let mut request = MethodRequest::new(
                super::ANOVA_ONEWAY_ID,
                "oneway-anova-reference",
                CompatibilityProfile::Neutral,
            );
            request
                .roles
                .insert("dependent".into(), vec!["value".into()]);
            request.roles.insert("group".into(), vec!["group".into()]);
            let result = run_method(&dataset, &request).unwrap();
            let ResultBlock::Table(table) = &result.blocks[0] else {
                panic!("one-way ANOVA output should be a table");
            };
            assert_eq!(table.id, "anova.oneway");
            assert_eq!(table.rows[0][0], super::TableCell::Integer(3));
            assert_eq!(table.rows[0][1], super::TableCell::Integer(15));
            assert_close(number_cell(&table.rows[0][3]), 2.0, 1.0e-12);
            assert_close(number_cell(&table.rows[0][4]), 12.0, 1.0e-12);
            assert_close(number_cell(&table.rows[0][10]), expected_f[index], 1.0e-10);
            assert_close(number_cell(&table.rows[0][11]), expected_p[index], 1.0e-10);
        }
    }

    #[test]
    fn one_way_anova_handles_missing_cases_frequency_weights_and_constant_response() {
        let raw = Dataset::new(
            "oneway-anova-weighted",
            "Weighted one-way ANOVA sample",
            7,
            vec![
                Column::new(
                    "value",
                    ColumnData::F64(vec![
                        Some(1.0),
                        Some(2.0),
                        Some(4.0),
                        Some(5.0),
                        Some(7.0),
                        Some(9.0),
                        None,
                    ]),
                )
                .unwrap(),
                Column::new(
                    "group",
                    ColumnData::Str(
                        ["a", "a", "b", "b", "c", "c", "c"]
                            .into_iter()
                            .map(|group| Some(group.to_owned()))
                            .collect(),
                    ),
                )
                .unwrap()
                .with_measure(stat_data::Measure::Nominal),
                Column::new(
                    "freq",
                    ColumnData::I64(vec![
                        Some(2),
                        Some(1),
                        Some(1),
                        Some(2),
                        Some(2),
                        Some(1),
                        Some(3),
                    ]),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let mut history = DatasetHistory::new(raw);
        history
            .apply(DatasetOperation::SetWeightColumn {
                column: Some("freq".into()),
            })
            .unwrap();
        let dataset = history.current_dataset();
        let mut request = MethodRequest::new(
            super::ANOVA_ONEWAY_ID,
            "oneway-anova-weighted",
            CompatibilityProfile::Neutral,
        );
        request
            .roles
            .insert("dependent".into(), vec!["value".into()]);
        request.roles.insert("group".into(), vec!["group".into()]);
        assert!(matches!(
            run_method(dataset, &request),
            Err(EngineError::InvalidRequest(_))
        ));
        request
            .options
            .insert("na_action".into(), MethodOptionValue::String("omit".into()));
        let result = run_method(dataset, &request).unwrap();
        let ResultBlock::Table(table) = &result.blocks[0] else {
            panic!("table expected");
        };
        assert_eq!(table.rows[0][1], super::TableCell::Integer(9));
        assert_eq!(table.rows[0][2], super::TableCell::Integer(1));
        assert!(matches!(
            table.rows[0][10],
            super::TableCell::Number(Some(_))
        ));
        assert!(matches!(
            table.rows[0][11],
            super::TableCell::Number(Some(_))
        ));
        assert_eq!(result.warnings.len(), 1);

        let expanded = Dataset::new(
            "oneway-anova-expanded",
            "Expanded weighted ANOVA sample",
            9,
            vec![
                Column::new(
                    "value",
                    ColumnData::F64(
                        [1.0, 1.0, 2.0, 4.0, 5.0, 5.0, 7.0, 7.0, 9.0]
                            .into_iter()
                            .map(Some)
                            .collect(),
                    ),
                )
                .unwrap(),
                Column::new(
                    "group",
                    ColumnData::Str(
                        ["a", "a", "a", "b", "b", "b", "c", "c", "c"]
                            .into_iter()
                            .map(|group| Some(group.to_owned()))
                            .collect(),
                    ),
                )
                .unwrap()
                .with_measure(stat_data::Measure::Nominal),
            ],
        )
        .unwrap();
        let mut expanded_request = MethodRequest::new(
            super::ANOVA_ONEWAY_ID,
            "oneway-anova-expanded",
            CompatibilityProfile::Neutral,
        );
        expanded_request
            .roles
            .insert("dependent".into(), vec!["value".into()]);
        expanded_request
            .roles
            .insert("group".into(), vec!["group".into()]);
        let expanded_result = run_method(&expanded, &expanded_request).unwrap();
        let ResultBlock::Table(expanded_table) = &expanded_result.blocks[0] else {
            panic!("table expected");
        };
        assert_close(
            number_cell(&table.rows[0][10]),
            number_cell(&expanded_table.rows[0][10]),
            1.0e-12,
        );
        assert_close(
            number_cell(&table.rows[0][11]),
            number_cell(&expanded_table.rows[0][11]),
            1.0e-12,
        );

        let constant = Dataset::new(
            "oneway-anova-constant",
            "Constant ANOVA response",
            6,
            vec![
                Column::new("value", ColumnData::F64(vec![Some(3.0); 6])).unwrap(),
                Column::new(
                    "group",
                    ColumnData::Str(
                        ["a", "a", "b", "b", "c", "c"]
                            .into_iter()
                            .map(|group| Some(group.to_owned()))
                            .collect(),
                    ),
                )
                .unwrap()
                .with_measure(stat_data::Measure::Nominal),
            ],
        )
        .unwrap();
        let mut constant_request = MethodRequest::new(
            super::ANOVA_ONEWAY_ID,
            "oneway-anova-constant",
            CompatibilityProfile::Neutral,
        );
        constant_request
            .roles
            .insert("dependent".into(), vec!["value".into()]);
        constant_request
            .roles
            .insert("group".into(), vec!["group".into()]);
        assert!(matches!(
            run_method(&constant, &constant_request),
            Err(EngineError::InvalidRequest(_))
        ));
    }

    #[test]
    fn one_sample_t_test_matches_all_saved_base_r_reference_fixtures() {
        let expected_t = [
            1.899028420821929,
            1.984378012768982,
            2.069727604716036,
            2.155077196663089,
            2.2404267886101414,
            2.325776380557194,
            2.411125972504247,
            2.496475564451301,
            2.5818251563983536,
            2.6671747483454062,
            2.752524340292459,
            2.8378739322395123,
        ];
        let expected_p = [
            0.09934785732707893,
            0.08761449340540074,
            0.07724781012109401,
            0.06810115738741851,
            0.06004006804969564,
            0.05294214968772646,
            0.046696707831308325,
            0.041204179109829216,
            0.03637543920258805,
            0.03213103764586909,
            0.02840040006269904,
            0.025121028437819815,
        ];
        let expected_low = [
            4.454483823355957,
            4.554483823355957,
            4.6544838233559584,
            4.754483823355958,
            4.854483823355958,
            4.954483823355957,
            5.054483823355957,
            5.1544838233559584,
            5.254483823355958,
            5.354483823355958,
            5.454483823355957,
            5.554483823355957,
        ];
        let expected_high = [
            9.995516176644042,
            10.095516176644042,
            10.195516176644045,
            10.295516176644043,
            10.395516176644042,
            10.495516176644042,
            10.59551617664404,
            10.695516176644043,
            10.795516176644043,
            10.895516176644044,
            10.995516176644042,
            11.095516176644042,
        ];
        let base = [2.0, 4.0, 5.0, 7.0, 8.0, 9.0, 10.0, 12.0];
        for index in 0..12 {
            let i = (index + 1) as f64;
            let values = base.map(|value| Some(value + i / 10.0));
            let dataset = Dataset::new(
                "one-sample-reference",
                "One-sample t R oracle fixture",
                values.len(),
                vec![Column::new("z", ColumnData::F64(values.to_vec())).unwrap()],
            )
            .unwrap();
            let mut request = MethodRequest::new(
                super::TTEST_ONE_SAMPLE_ID,
                "one-sample-reference",
                CompatibilityProfile::Neutral,
            );
            request.roles.insert("variables".into(), vec!["z".into()]);
            request
                .options
                .insert("mu".into(), MethodOptionValue::Number(5.0));
            request.options.insert(
                "alternative".into(),
                MethodOptionValue::String("two.sided".into()),
            );
            request
                .options
                .insert("confidence".into(), MethodOptionValue::Number(0.95));
            let result = run_method(&dataset, &request).unwrap();
            let ResultBlock::Table(table) = &result.blocks[0] else {
                panic!("one-sample t-test output should be a table");
            };
            assert_eq!(table.id, "ttest.one_sample");
            assert_eq!(table.rows[0][1], super::TableCell::Number(Some(8.0)));
            assert_close(number_cell(&table.rows[0][3]), 7.125 + i / 10.0, 1.0e-12);
            assert_close(number_cell(&table.rows[0][5]), expected_t[index], 1.0e-10);
            assert_close(number_cell(&table.rows[0][7]), expected_p[index], 1.0e-10);
            assert_close(number_cell(&table.rows[0][8]), expected_low[index], 1.0e-10);
            assert_close(
                number_cell(&table.rows[0][9]),
                expected_high[index],
                1.0e-10,
            );
        }
    }

    #[test]
    fn one_sample_t_test_handles_alternatives_missing_values_and_confidence_validation() {
        let dataset = Dataset::new(
            "one-sample-edge",
            "One-sample t edge cases",
            5,
            vec![Column::new(
                "x",
                ColumnData::F64(vec![Some(1.0), Some(2.0), None, Some(4.0), Some(5.0)]),
            )
            .unwrap()],
        )
        .unwrap();
        let mut request = MethodRequest::new(
            super::TTEST_ONE_SAMPLE_ID,
            "one-sample-edge",
            CompatibilityProfile::Neutral,
        );
        request.roles.insert("variables".into(), vec!["x".into()]);
        request
            .options
            .insert("mu".into(), MethodOptionValue::Number(2.0));
        request.options.insert(
            "alternative".into(),
            MethodOptionValue::String("greater".into()),
        );
        request
            .options
            .insert("confidence".into(), MethodOptionValue::Number(0.95));
        request
            .options
            .insert("na_action".into(), MethodOptionValue::String("fail".into()));
        assert!(matches!(
            run_method(&dataset, &request),
            Err(EngineError::InvalidRequest(_))
        ));
        request
            .options
            .insert("na_action".into(), MethodOptionValue::String("omit".into()));
        let result = run_method(&dataset, &request).unwrap();
        let ResultBlock::Table(table) = &result.blocks[0] else {
            panic!("table expected")
        };
        assert_eq!(table.rows[0][2], super::TableCell::Integer(1));
        assert!(matches!(
            table.rows[0][8],
            super::TableCell::Number(Some(_))
        ));
        assert_eq!(table.rows[0][9], super::TableCell::Number(None));

        request.options.insert(
            "alternative".into(),
            MethodOptionValue::String("less".into()),
        );
        let lower = run_method(&dataset, &request).unwrap();
        let ResultBlock::Table(lower_table) = &lower.blocks[0] else {
            panic!("table expected")
        };
        assert_eq!(lower_table.rows[0][8], super::TableCell::Number(None));
        assert!(matches!(
            lower_table.rows[0][9],
            super::TableCell::Number(Some(_))
        ));
        request
            .options
            .insert("confidence".into(), MethodOptionValue::Number(1.0));
        assert!(matches!(
            run_method(&dataset, &request),
            Err(EngineError::InvalidRequest(_))
        ));
    }

    #[test]
    fn frequency_weighted_one_sample_t_test_matches_explicit_replication() {
        let values = [1.0, 2.0, 4.0, 7.0];
        let weights = [1_i64, 2, 1, 2];
        let raw = Dataset::new(
            "one-sample-weighted",
            "Weighted one-sample t data",
            values.len(),
            vec![
                Column::new(
                    "x",
                    ColumnData::F64(values.iter().copied().map(Some).collect()),
                )
                .unwrap(),
                Column::new(
                    "freq",
                    ColumnData::I64(weights.iter().copied().map(Some).collect()),
                )
                .unwrap(),
            ],
        )
        .unwrap();
        let mut history = DatasetHistory::new(raw);
        history
            .apply(DatasetOperation::SetWeightColumn {
                column: Some("freq".to_owned()),
            })
            .unwrap();
        let weighted_dataset = history.current_dataset();
        let expanded_values = values
            .iter()
            .enumerate()
            .flat_map(|(index, value)| std::iter::repeat_n(Some(*value), weights[index] as usize))
            .collect::<Vec<_>>();
        let expanded_dataset = Dataset::new(
            "one-sample-expanded",
            "Replicated one-sample t data",
            expanded_values.len(),
            vec![Column::new("x", ColumnData::F64(expanded_values)).unwrap()],
        )
        .unwrap();
        let mut weighted_request = MethodRequest::new(
            super::TTEST_ONE_SAMPLE_ID,
            "one-sample-weighted",
            CompatibilityProfile::Neutral,
        );
        weighted_request
            .roles
            .insert("variables".into(), vec!["x".into()]);
        weighted_request
            .options
            .insert("mu".into(), MethodOptionValue::Number(2.0));
        let mut expanded_request = weighted_request.clone();
        expanded_request.dataset_id = "one-sample-expanded".to_owned();
        let weighted = run_method(weighted_dataset, &weighted_request).unwrap();
        let expanded = run_method(&expanded_dataset, &expanded_request).unwrap();
        let (ResultBlock::Table(weighted_table), ResultBlock::Table(expanded_table)) =
            (&weighted.blocks[0], &expanded.blocks[0])
        else {
            panic!("one-sample t-test output should be a table");
        };
        for column in [1_usize, 3, 4, 5, 6, 7, 8, 9] {
            match (
                &weighted_table.rows[0][column],
                &expanded_table.rows[0][column],
            ) {
                (
                    super::TableCell::Number(Some(actual)),
                    super::TableCell::Number(Some(expected)),
                ) => assert_close(*actual, *expected, 1.0e-12),
                (actual, expected) => assert_eq!(actual, expected),
            }
        }
    }

    #[test]
    fn bartlett_matches_all_saved_base_r_reference_fixtures() {
        let expected_statistic = [
            0.014985694541571703,
            0.05626851747279993,
            0.1190921888963242,
            0.19954707990760845,
            0.2944070348603045,
            0.4010010117767347,
            0.5171111811631217,
            0.6408914158178145,
            0.7708016749673336,
            0.9055548930092701,
            1.0440737820464565,
            1.1854555455677254,
        ];
        let expected_p = [
            0.9925351541289417,
            0.9722578239312866,
            0.9421921027652381,
            0.9050423507631093,
            0.8631182999218922,
            0.8183210760465144,
            0.7721661046932239,
            0.7258254588208717,
            0.6801779407407449,
            0.6358596306638659,
            0.5933108068765566,
            0.5528172662837773,
        ];
        let base = [2.0, 4.0, 5.0, 6.0, 8.0];
        for index in 0..12 {
            let i = (index + 1) as f64;
            let values = base
                .into_iter()
                .chain(base.map(|value| value * (1.0 + i / 30.0)))
                .chain(base.map(|value| value * (1.0 + i / 15.0)))
                .map(Some)
                .collect::<Vec<_>>();
            let groups = (0..3)
                .flat_map(|group| std::iter::repeat_n(Some(["a", "b", "c"][group].to_owned()), 5))
                .collect::<Vec<_>>();
            let dataset = Dataset::new(
                "bartlett-reference",
                "Bartlett R oracle fixture",
                15,
                vec![
                    Column::new("value", ColumnData::F64(values)).unwrap(),
                    Column::new("group", ColumnData::Str(groups))
                        .unwrap()
                        .with_measure(stat_data::Measure::Nominal),
                ],
            )
            .unwrap();
            let mut request = MethodRequest::new(
                super::BARTLETT_ID,
                "bartlett-reference",
                CompatibilityProfile::Neutral,
            );
            request
                .roles
                .insert("dependent".into(), vec!["value".into()]);
            request.roles.insert("group".into(), vec!["group".into()]);
            let result = run_method(&dataset, &request).unwrap();
            let ResultBlock::Table(table) = &result.blocks[0] else {
                panic!("Bartlett output should be a table");
            };
            assert_eq!(table.id, "assumptions.bartlett");
            assert_eq!(table.rows[0][2], super::TableCell::Number(Some(15.0)));
            assert_close(
                number_cell(&table.rows[0][4]),
                expected_statistic[index],
                1.0e-10,
            );
            assert_close(number_cell(&table.rows[0][6]), expected_p[index], 1.0e-10);
        }
    }

    #[test]
    fn levene_matches_all_saved_base_r_reference_fixtures() {
        let expected_f = [
            0.30250042857492715,
            0.3332853371730264,
            0.36571428571428577,
            0.39964975344485976,
            0.4349612770665403,
            0.4715252887295899,
            0.5092249322493224,
            0.547949861907797,
            0.5875960277309354,
            0.6280654506875585,
            0.6692659908423813,
            0.7111111111111114,
        ];
        let expected_p = [
            0.7444408546104642,
            0.7229914682314476,
            0.7011721362127028,
            0.6791571318043603,
            0.6571006173891094,
            0.6351372534798914,
            0.6133831292983861,
            0.5919369225878659,
            0.570881209264146,
            0.550283856595742,
            0.5301994461355635,
            0.5106706841434743,
        ];
        let base = [2.0, 4.0, 5.0, 6.0, 8.0];
        for index in 0..12 {
            let i = (index + 1) as f64;
            let values = base
                .into_iter()
                .chain(base.map(|value| 1.3 * value + i / 10.0))
                .chain(base.map(|value| (1.5 + i / 30.0) * value + i / 5.0))
                .map(Some)
                .collect::<Vec<_>>();
            let groups = (0..3)
                .flat_map(|group| std::iter::repeat_n(Some(["a", "b", "c"][group].to_owned()), 5))
                .collect::<Vec<_>>();
            let dataset = Dataset::new(
                "levene-reference",
                "Levene R oracle fixture",
                15,
                vec![
                    Column::new("value", ColumnData::F64(values)).unwrap(),
                    Column::new("group", ColumnData::Str(groups))
                        .unwrap()
                        .with_measure(stat_data::Measure::Nominal),
                ],
            )
            .unwrap();
            let mut request = MethodRequest::new(
                super::LEVENE_ID,
                "levene-reference",
                CompatibilityProfile::Neutral,
            );
            request
                .roles
                .insert("variables".into(), vec!["value".into()]);
            request.roles.insert("groups".into(), vec!["group".into()]);
            let result = run_method(&dataset, &request).unwrap();
            let ResultBlock::Table(table) = &result.blocks[0] else {
                panic!("Levene output should be a table");
            };
            assert_eq!(table.rows[0][2], super::TableCell::Number(Some(15.0)));
            assert_close(number_cell(&table.rows[0][4]), expected_f[index], 1.0e-10);
            assert_close(number_cell(&table.rows[0][7]), expected_p[index], 1.0e-10);
        }
    }

    #[test]
    fn shapiro_wilk_matches_royston_reference_fixture() {
        let values = [
            -2.4, -1.7, -1.1, -0.6, -0.3, 0.0, 0.2, 0.4, 0.7, 1.0, 1.5, 2.52,
        ];
        let column =
            Column::new("x", ColumnData::F64(values.into_iter().map(Some).collect())).unwrap();
        let dataset =
            Dataset::new("shapiro", "Shapiro fixture", values.len(), vec![column]).unwrap();
        let mut request = MethodRequest::new(
            super::SHAPIRO_WILK_ID,
            "shapiro",
            CompatibilityProfile::Neutral,
        );
        request.roles.insert("variables".into(), vec!["x".into()]);
        let result = run_method(&dataset, &request).unwrap();
        assert_eq!(result.blocks.len(), 1);
        assert_eq!(result.references.len(), 2);
        let ResultBlock::Table(table) = &result.blocks[0] else {
            panic!("Shapiro-Wilk result should be a table");
        };
        assert_eq!(table.id, "assumptions.shapiro_wilk");
        assert_eq!(table.rows[0][1], super::TableCell::Integer(12));
        assert_close(number_cell(&table.rows[0][3]), 0.9952101795682439, 1.0e-10);
        assert_close(number_cell(&table.rows[0][4]), 0.9999995684841857, 1.0e-10);
    }

    #[test]
    fn shapiro_wilk_matches_all_saved_royston_fixture_values() {
        let last_values = [
            2.52, 2.54, 2.56, 2.58, 2.60, 2.62, 2.64, 2.66, 2.68, 2.70, 2.72, 2.74,
        ];
        let expected_w = [
            0.9952101795682439,
            0.9951766727234719,
            0.9951199283000187,
            0.9950402897183938,
            0.9949380985545542,
            0.9948136944657491,
            0.994667415119509,
            0.9944995961257116,
            0.9943105709716897,
            0.9941006709603057,
            0.9938702251509463,
            0.9936195603033741,
        ];
        let expected_p = [
            0.9999995684841857,
            0.9999995375129507,
            0.9999994806841342,
            0.9999993908379824,
            0.9999992562054988,
            0.9999990584846791,
            0.9999987698577912,
            0.9999983485158197,
            0.9999977320823386,
            0.9999968281186314,
            0.9999955006477284,
            0.9999935513685894,
        ];
        for index in 0..last_values.len() {
            let values = vec![
                -2.4,
                -1.7,
                -1.1,
                -0.6,
                -0.3,
                0.0,
                0.2,
                0.4,
                0.7,
                1.0,
                1.5,
                last_values[index],
            ];
            let (w, p) = super::shapiro_wilk_statistic(&values, None).unwrap();
            assert_close(w, expected_w[index], 1.0e-10);
            assert_close(p, expected_p[index], 1.0e-10);
        }
        let (w, p) = super::shapiro_wilk_statistic(&[1.0, 2.0, 3.0], None).unwrap();
        assert_close(w, 1.0, 1.0e-12);
        assert_close(p, 1.0, 1.0e-12);
    }

    #[test]
    fn shapiro_wilk_missing_policy_and_constant_sample_are_explicit() {
        let column = Column::new(
            "x",
            ColumnData::F64(vec![Some(1.0), Some(2.0), None, Some(4.0)]),
        )
        .unwrap();
        let dataset = Dataset::new("shapiro-missing", "Shapiro missing", 4, vec![column]).unwrap();
        let mut request = MethodRequest::new(
            super::SHAPIRO_WILK_ID,
            "shapiro-missing",
            CompatibilityProfile::Neutral,
        );
        request.roles.insert("variables".into(), vec!["x".into()]);
        assert!(matches!(
            run_method(&dataset, &request),
            Err(EngineError::InvalidRequest(_))
        ));
        request
            .options
            .insert("na_action".into(), MethodOptionValue::String("omit".into()));
        let result = run_method(&dataset, &request).unwrap();
        let ResultBlock::Table(table) = &result.blocks[0] else {
            panic!("table expected")
        };
        assert_eq!(table.rows[0][1], super::TableCell::Integer(3));
        assert_eq!(table.rows[0][2], super::TableCell::Integer(1));
        let constant = [2.0; 4];
        let dataset = Dataset::new(
            "shapiro-constant",
            "Constant sample",
            constant.len(),
            vec![Column::new(
                "x",
                ColumnData::F64(constant.into_iter().map(Some).collect()),
            )
            .unwrap()],
        )
        .unwrap();
        let mut constant_request = MethodRequest::new(
            super::SHAPIRO_WILK_ID,
            "shapiro-constant",
            CompatibilityProfile::Neutral,
        );
        constant_request
            .roles
            .insert("variables".into(), vec!["x".into()]);
        assert!(matches!(
            run_method(&dataset, &constant_request),
            Err(EngineError::InvalidRequest(_))
        ));
    }

    #[test]
    fn engine_dispatches_real_ols_and_rejects_unimplemented_methods() {
        let x = Column::new(
            "x",
            ColumnData::F64(vec![Some(1.0), Some(2.0), Some(3.0), Some(4.0)]),
        )
        .unwrap();
        let y = Column::new(
            "y",
            ColumnData::F64(vec![Some(6.0), Some(6.5), Some(7.0), Some(7.5)]),
        )
        .unwrap();
        let dataset = Dataset::new("regression", "OLS example", 4, vec![x, y]).unwrap();
        let mut request =
            MethodRequest::new(super::OLS_ID, "regression", CompatibilityProfile::Neutral);
        request
            .roles
            .insert("dependent".to_owned(), vec!["y".to_owned()]);
        request
            .roles
            .insert("predictors".to_owned(), vec!["x".to_owned()]);
        request.options = BTreeMap::from([(
            "include_intercept".to_owned(),
            MethodOptionValue::Boolean(true),
        )]);
        let result = run_method(&dataset, &request).unwrap();
        assert_eq!(result.blocks.len(), 2);
        match &result.blocks[0] {
            ResultBlock::Table(table) => {
                assert_eq!(
                    table.rows[0][0],
                    super::TableCell::Text("(Intercept)".to_owned())
                );
                match &table.rows[0][1] {
                    super::TableCell::Number(Some(value)) => assert_close(*value, 5.5, 1.0e-12),
                    _ => panic!("intercept estimate should be numeric"),
                }
                match &table.rows[1][1] {
                    super::TableCell::Number(Some(value)) => assert_close(*value, 0.5, 1.0e-12),
                    _ => panic!("slope estimate should be numeric"),
                }
                assert_eq!(table.columns[2].key, "standard_error");
                assert_eq!(table.rows[0].len(), table.columns.len());
                match &table.rows[0][2] {
                    super::TableCell::Number(Some(value)) => assert_close(*value, 0.0, 1.0e-12),
                    _ => panic!("intercept standard error should be numeric"),
                }
            }
            ResultBlock::Chart(_) => panic!("OLS coefficients are a table"),
        }

        let mut lilliefors =
            MethodRequest::new(LILLIEFORS_ID, "regression", CompatibilityProfile::Neutral);
        lilliefors
            .roles
            .insert("variables".to_owned(), vec!["y".to_owned()]);
        let lilliefors_result = run_method(&dataset, &lilliefors).unwrap();
        assert_eq!(lilliefors_result.blocks.len(), 1);
        assert!(matches!(
            &lilliefors_result.blocks[0],
            ResultBlock::Table(table) if table.id == LILLIEFORS_ID
        ));

        let mut frequencies = MethodRequest::new(
            DESCRIPTIVES_FREQUENCIES_ID,
            "regression",
            CompatibilityProfile::Neutral,
        );
        frequencies
            .roles
            .insert("variables".to_owned(), vec!["x".to_owned()]);
        let frequencies_result = run_method(&dataset, &frequencies).unwrap();
        assert_eq!(frequencies_result.blocks.len(), 1);
        assert!(matches!(
            &frequencies_result.blocks[0],
            ResultBlock::Table(table) if table.id == "descriptives.frequencies.1"
        ));
    }

    #[test]
    fn engine_never_silently_ignores_a_sem_model_payload() {
        let column = Column::new("x", ColumnData::F64(vec![Some(1.0), Some(2.0)])).unwrap();
        let dataset = Dataset::new("d", "Model guard", 2, vec![column]).unwrap();
        let mut request = MethodRequest::new(
            super::DESCRIPTIVES_SUMMARY_ID,
            "d",
            CompatibilityProfile::Neutral,
        );
        request
            .roles
            .insert("variables".to_owned(), vec!["x".to_owned()]);
        request.model = Some(SemModelSpecification {
            constructs: Vec::new(),
            paths: Vec::new(),
            moderations: Vec::new(),
            layout: BTreeMap::new(),
        });
        assert!(matches!(
            run_method(&dataset, &request),
            Err(EngineError::InvalidRequest(_))
        ));
    }

    #[test]
    fn engine_rejects_wrong_profile_dataset_and_option_types() {
        let x = Column::new("x", ColumnData::F64(vec![Some(1.0), Some(2.0), Some(3.0)])).unwrap();
        let y = Column::new("y", ColumnData::F64(vec![Some(2.0), Some(3.0), Some(4.0)])).unwrap();
        let dataset = Dataset::new("d", "Demo", 3, vec![x, y]).unwrap();
        let mut request = MethodRequest::new(super::OLS_ID, "other", CompatibilityProfile::Neutral);
        request
            .roles
            .insert("dependent".to_owned(), vec!["y".to_owned()]);
        request
            .roles
            .insert("predictors".to_owned(), vec!["x".to_owned()]);
        assert!(matches!(
            run_method(&dataset, &request),
            Err(EngineError::InvalidRequest(_))
        ));

        request.dataset_id = "d".to_owned();
        request.profile = CompatibilityProfile::Spss;
        assert!(matches!(
            run_method(&dataset, &request),
            Err(EngineError::UnsupportedProfile { .. })
        ));

        request.profile = CompatibilityProfile::Neutral;
        request.options.insert(
            "include_intercept".to_owned(),
            MethodOptionValue::String("true".to_owned()),
        );
        assert!(matches!(
            run_method(&dataset, &request),
            Err(EngineError::InvalidRequest(_))
        ));
    }

    #[test]
    fn ols_with_intercept_returns_known_coefficients_and_fit_statistics() {
        let predictors = Matrix::new(4, 1, vec![1.0, 2.0, 3.0, 4.0]).unwrap();
        let result = fit_ols(&predictors, &[6.0, 6.5, 7.0, 7.5], true).unwrap();
        assert_close(result.coefficients[0], 5.5, 1.0e-12);
        assert_close(result.coefficients[1], 0.5, 1.0e-12);
        assert_eq!(result.nobs, 4);
        assert_eq!(result.n_parameters, 2);
        assert_eq!(result.df_residual, 2);
        assert_close(result.r_squared.unwrap(), 1.0, 1.0e-12);
        assert_close(result.residual_std_error, 0.0, 1.0e-7);
    }

    #[test]
    fn ols_reports_coefficient_standard_errors_from_qr_covariance() {
        let predictors = Matrix::new(3, 1, vec![-1.0, 0.0, 1.0]).unwrap();
        let result = fit_ols(&predictors, &[1.0, 2.0, 4.0], true).unwrap();
        assert_close(result.coefficients[0], 7.0 / 3.0, 1.0e-12);
        assert_close(result.coefficients[1], 1.5, 1.0e-12);
        assert_close(result.residual_std_error, (1.0 / 6.0_f64).sqrt(), 1.0e-12);
        assert_close(
            result.coefficient_standard_errors[0],
            (1.0 / 18.0_f64).sqrt(),
            1.0e-12,
        );
        assert_close(
            result.coefficient_standard_errors[1],
            (1.0 / 12.0_f64).sqrt(),
            1.0e-12,
        );
    }

    #[test]
    fn ols_without_intercept_uses_uncentered_r_squared() {
        let predictors = Matrix::new(3, 1, vec![1.0, 2.0, 3.0]).unwrap();
        let result = fit_ols(&predictors, &[2.0, 4.0, 6.0], false).unwrap();
        assert_close(result.coefficients[0], 2.0, 1.0e-12);
        assert_close(result.r_squared.unwrap(), 1.0, 1.0e-12);
    }

    #[test]
    fn polynomial_basis_is_not_centered_when_intercept_is_omitted() {
        let predictors = Matrix::new(
            5,
            2,
            vec![-2.0, 4.0, -1.0, 1.0, 0.0, 0.0, 1.0, 1.0, 2.0, 4.0],
        )
        .unwrap();
        let result = fit_ols(&predictors, &[8.0, 1.0, 0.0, 5.0, 16.0], false).unwrap();
        assert_close(result.coefficients[0], 2.0, 1.0e-12);
        assert_close(result.coefficients[1], 3.0, 1.0e-12);
        assert!(!result.include_intercept);
    }

    #[test]
    fn bottom_up_merge_sort_orders_odd_and_even_inputs() {
        let cases: &[(&[f64], f64, f64, f64)] = &[
            (&[3.0, 1.0], 1.5, 2.0, 2.5),
            (&[5.0, 2.0, 4.0, 1.0], 1.75, 3.0, 4.25),
            (&[8.0, 3.0, 7.0, 1.0, 6.0], 3.0, 6.0, 7.0),
        ];
        for &(values, q1, median, q3) in cases {
            let input = values.iter().copied().map(Some).collect::<Vec<_>>();
            let summary = summarize_numeric(&input).unwrap();
            assert_eq!(
                summary.min,
                values.iter().copied().fold(f64::INFINITY, f64::min)
            );
            assert_eq!(
                summary.max,
                values.iter().copied().fold(f64::NEG_INFINITY, f64::max)
            );
            assert_close(summary.q1, q1, 1.0e-12);
            assert_close(summary.median, median, 1.0e-12);
            assert_close(summary.q3, q3, 1.0e-12);
        }
    }

    #[test]
    fn cancellable_summary_and_ols_honor_pre_requested_cancellation() {
        let cancellation = AtomicBool::new(true);
        assert!(matches!(
            summarize_numeric_cancellable(&[Some(1.0)], &cancellation),
            Err(EngineError::Cancelled)
        ));
        let design = Matrix::new(3, 1, vec![1.0, 2.0, 3.0]).unwrap();
        assert!(matches!(
            fit_ols_cancellable(&design, &[2.0, 4.0, 6.0], true, &cancellation),
            Err(EngineError::Cancelled)
        ));
    }

    #[test]
    fn summary_observes_async_cancellation_within_one_second() {
        let values = (0..1_000_000)
            .rev()
            .map(|value| Some(value as f64))
            .collect::<Vec<_>>();
        let cancelled = Arc::new(AtomicBool::new(false));
        let worker_cancelled = Arc::clone(&cancelled);
        let barrier = Arc::new(Barrier::new(2));
        let worker_barrier = Arc::clone(&barrier);
        let worker = std::thread::spawn(move || {
            worker_barrier.wait();
            summarize_numeric_cancellable(&values, &worker_cancelled)
        });

        barrier.wait();
        std::thread::sleep(Duration::from_millis(5));
        let cancel_started = Instant::now();
        cancelled.store(true, Ordering::Release);
        assert!(matches!(
            worker.join().unwrap(),
            Err(EngineError::Cancelled)
        ));
        assert!(cancel_started.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn ols_rejects_too_few_observations_and_rank_deficiency() {
        let square = Matrix::new(2, 2, vec![1.0, 1.0, 1.0, 2.0]).unwrap();
        assert!(matches!(
            fit_ols(&square, &[1.0, 2.0], false),
            Err(EngineError::TooFewObservations { .. })
        ));

        let collinear = Matrix::new(4, 2, vec![1.0, 1.0, 2.0, 2.0, 3.0, 3.0, 4.0, 4.0]).unwrap();
        assert!(matches!(
            fit_ols(&collinear, &[1.0, 2.0, 3.0, 4.0], false),
            Err(EngineError::Linalg(LinalgError::RankDeficient { .. }))
        ));
    }
}
