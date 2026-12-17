//! Typed statistical calculations for the StatForge core.
//!
//! This initial engine layer exposes numeric descriptives and ordinary least
//! squares over the dependency-free `stat-linalg` and `stat-data` crates. It is
//! not yet the v1 JSON/UniFFI catalogue implementation.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::sync::atomic::{AtomicBool, Ordering};

use stat_data::{Column, ColumnData, Dataset, Value};
use stat_linalg::{LinalgError, Matrix};

mod registry;
pub use registry::{
    method_catalog, method_descriptor, method_ids, CompatibilityProfile, MethodDescriptor,
    MethodOptionDescriptor, MethodOptionKind, MethodOptionValue, MethodReferenceDescriptor,
    MethodSlot, MethodStatus, DESCRIPTIVES_SUMMARY_ID, OLS_ID,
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
    pub min: f64,
    pub q1: f64,
    pub median: f64,
    pub q3: f64,
    pub max: f64,
    pub iqr: f64,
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

    let mut mean = 0.0_f64;
    let mut sum_squared_deviations = 0.0_f64;
    for (index, value) in observed.iter().enumerate() {
        if index & 1023 == 0 {
            check_cancelled(cancelled)?;
        }
        let count = (index + 1) as f64;
        let delta = *value - mean;
        mean += delta / count;
        let delta_after_update = *value - mean;
        sum_squared_deviations += delta * delta_after_update;
        if !mean.is_finite() || !sum_squared_deviations.is_finite() {
            return Err(EngineError::NonFiniteIntermediate { index });
        }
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

    let sample_std_dev = if observed.len() > 1 {
        Some((sum_squared_deviations.max(0.0) / (observed.len() - 1) as f64).sqrt())
    } else {
        None
    };
    let standard_error_mean =
        sample_std_dev.map(|std_dev| std_dev / (observed.len() as f64).sqrt());

    check_cancelled(cancelled)?;
    Ok(DescriptiveSummary {
        n: observed.len(),
        missing,
        mean,
        sample_std_dev,
        standard_error_mean,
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
            add_neumaier_component(
                &mut fitted,
                &mut compensation,
                product_error,
                row,
            )?;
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

/// Request payload consumed by the typed engine before JSON/UniFFI adaptation.
#[derive(Debug, Clone, PartialEq)]
pub struct MethodRequest {
    pub method_id: String,
    pub dataset_id: String,
    pub profile: CompatibilityProfile,
    pub roles: BTreeMap<String, Vec<String>>,
    pub options: BTreeMap<String, MethodOptionValue>,
    pub seed: u64,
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

/// Runs one catalogued method against an in-memory dataset. In this walking
/// skeleton only numeric descriptives and neutral-profile OLS are executable;
/// all other registered methods return an explicit planned-method error.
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
        references: Vec::new(),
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
    let mut rows = Vec::new();
    rows.try_reserve_exact(variables.len())
        .map_err(|_| EngineError::AllocationFailed)?;
    for name in variables {
        check_cancelled(cancelled)?;
        let column = dataset
            .column(name)
            .ok_or_else(|| EngineError::ColumnNotFound(name.clone()))?;
        let summary = summarize_column_inner(column, cancelled)?;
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
        ],
        rows,
        notes: vec![
            "Standard deviation uses denominator n-1; quartiles use Hyndman-Fan type 7.".to_owned(),
        ],
    })])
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
    let mut dropped_rows = 0usize;

    for row in 0..dataset.row_count() {
        if row & 1023 == 0 {
            check_cancelled(cancelled)?;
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
    }
    if response_values.is_empty() {
        return Err(EngineError::EmptySample);
    }
    let predictors_matrix = Matrix::new(response_values.len(), predictors.len(), design_values)?;
    let fit = match cancelled {
        Some(flag) => fit_ols_cancellable(
            &predictors_matrix,
            &response_values,
            include_intercept,
            flag,
        )?,
        None => fit_ols(&predictors_matrix, &response_values, include_intercept)?,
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
                notes: vec![
                    "Coefficients are estimated by Householder QR; standard errors use the homoskedastic OLS covariance estimate."
                        .to_owned(),
                ],
            }),
            ResultBlock::Table(TableBlock {
                id: "ols.fit".to_owned(),
                title: "Model Fit".to_owned(),
                columns: vec![
                    table_column("statistic", "Statistic", "text", 0),
                    table_column("value", "Value", "num", 8),
                ],
                rows: fit_rows,
                notes: vec!["R squared is uncentered when no intercept is fitted.".to_owned()],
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
        fit_ols, fit_ols_cancellable, run_method, summarize_column, summarize_numeric,
        summarize_numeric_cancellable, CompatibilityProfile, EngineError, MethodOptionValue,
        MethodRequest, ResultBlock,
    };
    use stat_data::{Column, ColumnData, Dataset, Value};
    use stat_linalg::{LinalgError, Matrix};

    fn assert_close(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "actual {actual}, expected {expected}, tolerance {tolerance}"
        );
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
            }
        }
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
        }

        let mut planned = MethodRequest::new(
            "general.ttest.one_sample",
            "regression",
            CompatibilityProfile::Neutral,
        );
        planned
            .roles
            .insert("variables".to_owned(), vec!["y".to_owned()]);
        assert!(matches!(
            run_method(&dataset, &planned),
            Err(EngineError::MethodNotImplemented(_))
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
