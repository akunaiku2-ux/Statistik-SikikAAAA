//! Safe, dependency-free linear algebra foundations for the StatForge engine.
//!
//! The first implementation focuses on rectangular Householder QR and
//! least-squares solving. It deliberately returns an explicit rank error for
//! singular or underdetermined designs instead of silently producing unstable
//! coefficients.

use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::sync::atomic::{AtomicBool, Ordering};

/// Errors produced by the linear algebra primitives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinalgError {
    ShapeMismatch {
        expected: usize,
        actual: usize,
    },
    DimensionMismatch {
        left_cols: usize,
        right_rows: usize,
    },
    VectorLengthMismatch {
        expected: usize,
        actual: usize,
    },
    IndexOutOfBounds {
        row: usize,
        col: usize,
        rows: usize,
        cols: usize,
    },
    Underdetermined {
        rows: usize,
        cols: usize,
    },
    RankDeficient {
        column: usize,
        estimated_rank: usize,
    },
    NotSquare {
        rows: usize,
        cols: usize,
    },
    NotSymmetric {
        row: usize,
        col: usize,
    },
    NotPositiveDefinite {
        pivot: usize,
    },
    NotConverged {
        sweeps: usize,
    },
    NonFiniteInput {
        row: usize,
        col: usize,
    },
    NonFiniteIntermediate {
        row: usize,
        col: usize,
    },
    SizeOverflow,
    AllocationFailed,
    Cancelled,
    InvalidTolerance,
}

impl Display for LinalgError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::ShapeMismatch { expected, actual } => {
                write!(f, "matrix requires {expected} values but received {actual}")
            }
            Self::DimensionMismatch {
                left_cols,
                right_rows,
            } => write!(
                f,
                "matrix product dimensions do not agree: {left_cols} != {right_rows}"
            ),
            Self::VectorLengthMismatch { expected, actual } => {
                write!(f, "vector length must be {expected} but received {actual}")
            }
            Self::IndexOutOfBounds {
                row,
                col,
                rows,
                cols,
            } => write!(
                f,
                "matrix index ({row}, {col}) is outside {rows}x{cols} bounds"
            ),
            Self::Underdetermined { rows, cols } => {
                write!(f, "least-squares system has {rows} rows but {cols} columns")
            }
            Self::RankDeficient {
                column,
                estimated_rank,
            } => write!(
                f,
                "matrix is rank deficient at column {column}; estimated rank is {estimated_rank}"
            ),
            Self::NotSquare { rows, cols } => write!(
                f,
                "Cholesky factorization needs a square matrix but received {rows}x{cols}"
            ),
            Self::NotSymmetric { row, col } => write!(
                f,
                "Cholesky needs a symmetric matrix but ({row}, {col}) is asymmetric"
            ),
            Self::NotPositiveDefinite { pivot } => write!(
                f,
                "matrix is not positive definite: pivot {pivot} is not strictly positive"
            ),
            Self::NotConverged { sweeps } => {
                write!(
                    f,
                    "iterative decomposition did not converge in {sweeps} sweeps"
                )
            }
            Self::NonFiniteInput { row, col } => {
                write!(f, "matrix input at ({row}, {col}) is not finite")
            }
            Self::NonFiniteIntermediate { row, col } => {
                write!(f, "non-finite numerical result at ({row}, {col})")
            }
            Self::SizeOverflow => f.write_str("matrix dimensions overflow addressable size"),
            Self::AllocationFailed => f.write_str("unable to allocate matrix storage"),
            Self::Cancelled => f.write_str("operation was cancelled"),
            Self::InvalidTolerance => f.write_str("rank tolerance must be finite and non-negative"),
        }
    }
}

impl Error for LinalgError {}

/// A dense row-major matrix backed by a single contiguous allocation.
#[derive(Debug, Clone, PartialEq)]
pub struct Matrix {
    rows: usize,
    cols: usize,
    data: Vec<f64>,
}

impl Matrix {
    /// Creates a matrix from row-major values.
    pub fn new(rows: usize, cols: usize, data: Vec<f64>) -> Result<Self, LinalgError> {
        let expected = rows.checked_mul(cols).ok_or(LinalgError::SizeOverflow)?;
        if data.len() != expected {
            return Err(LinalgError::ShapeMismatch {
                expected,
                actual: data.len(),
            });
        }
        Ok(Self { rows, cols, data })
    }

    /// Creates a zero-filled matrix while reporting size and allocation errors.
    pub fn zeros(rows: usize, cols: usize) -> Result<Self, LinalgError> {
        let len = rows.checked_mul(cols).ok_or(LinalgError::SizeOverflow)?;
        let mut data = Vec::new();
        data.try_reserve_exact(len)
            .map_err(|_| LinalgError::AllocationFailed)?;
        data.resize(len, 0.0);
        Ok(Self { rows, cols, data })
    }

    fn zeros_cancellable(
        rows: usize,
        cols: usize,
        cancelled: Option<&AtomicBool>,
    ) -> Result<Self, LinalgError> {
        check_cancellation(cancelled)?;
        let len = rows.checked_mul(cols).ok_or(LinalgError::SizeOverflow)?;
        let mut data = Vec::new();
        data.try_reserve_exact(len)
            .map_err(|_| LinalgError::AllocationFailed)?;
        for index in 0..len {
            if index & 1023 == 0 {
                check_cancellation(cancelled)?;
            }
            data.push(0.0);
        }
        Ok(Self { rows, cols, data })
    }

    /// Creates an identity matrix.
    pub fn identity(order: usize) -> Result<Self, LinalgError> {
        let mut matrix = Self::zeros(order, order)?;
        for i in 0..order {
            matrix.data[i * order + i] = 1.0;
        }
        Ok(matrix)
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    /// Returns the row-major backing values as an immutable slice.
    pub fn as_slice(&self) -> &[f64] {
        &self.data
    }

    /// Returns a cell if both indices are in bounds.
    pub fn get(&self, row: usize, col: usize) -> Option<f64> {
        if row >= self.rows || col >= self.cols {
            return None;
        }
        Some(self.data[row * self.cols + col])
    }

    /// Sets one cell, returning a checked bounds error when necessary.
    pub fn set(&mut self, row: usize, col: usize, value: f64) -> Result<(), LinalgError> {
        if row >= self.rows || col >= self.cols {
            return Err(LinalgError::IndexOutOfBounds {
                row,
                col,
                rows: self.rows,
                cols: self.cols,
            });
        }
        self.data[row * self.cols + col] = value;
        Ok(())
    }

    /// Returns the transpose of this matrix.
    pub fn transpose(&self) -> Result<Self, LinalgError> {
        let mut transposed = Self::zeros(self.cols, self.rows)?;
        for row in 0..self.rows {
            for col in 0..self.cols {
                transposed.data[col * self.rows + row] = self.data[row * self.cols + col];
            }
        }
        Ok(transposed)
    }

    /// Multiplies two matrices using row-major storage.
    pub fn multiply(&self, rhs: &Self) -> Result<Self, LinalgError> {
        if self.cols != rhs.rows {
            return Err(LinalgError::DimensionMismatch {
                left_cols: self.cols,
                right_rows: rhs.rows,
            });
        }
        self.validate_finite(None)?;
        rhs.validate_finite(None)?;

        let mut product = Self::zeros(self.rows, rhs.cols)?;
        for row in 0..self.rows {
            for inner in 0..self.cols {
                let left = self.data[row * self.cols + inner];
                for col in 0..rhs.cols {
                    let index = row * rhs.cols + col;
                    product.data[index] += left * rhs.data[inner * rhs.cols + col];
                    if !product.data[index].is_finite() {
                        return Err(LinalgError::NonFiniteIntermediate { row, col });
                    }
                }
            }
        }
        Ok(product)
    }

    /// Computes the Frobenius norm using `hypot` to limit avoidable overflow
    /// and underflow in the accumulation.
    pub fn frobenius_norm(&self) -> f64 {
        self.data
            .iter()
            .fold(0.0_f64, |norm, value| norm.hypot(*value))
    }

    /// Computes a thin Householder QR factorization, `A = Q R`, for `rows >= cols`.
    ///
    /// `Q` has shape `rows x cols`; `R` is square and upper triangular. Input
    /// columns are normalized before rank detection and `R` is rescaled before
    /// return, so predictors measured in different units are not mistaken for
    /// a singular design. Reflectors are stored in the lower part of a working
    /// copy, keeping storage linear in the input matrix size.
    pub fn qr_decompose(&self) -> Result<QrDecomposition, LinalgError> {
        self.qr_decompose_inner(None)
    }

    /// Computes QR while checking `cancelled` at bounded intervals in heavy
    /// loops. The token is observed with acquire ordering.
    pub fn qr_decompose_cancellable(
        &self,
        cancelled: &AtomicBool,
    ) -> Result<QrDecomposition, LinalgError> {
        self.qr_decompose_inner(Some(cancelled))
    }

    fn qr_decompose_inner(
        &self,
        cancelled: Option<&AtomicBool>,
    ) -> Result<QrDecomposition, LinalgError> {
        check_cancellation(cancelled)?;
        let rows = self.rows;
        let cols = self.cols;
        if rows < cols {
            return Err(LinalgError::Underdetermined { rows, cols });
        }
        self.validate_finite(cancelled)?;

        let mut r_work = Self::zeros_cancellable(rows, cols, cancelled)?;
        let mut column_scales = zero_vector(cols, cancelled)?;
        for col in 0..cols {
            check_cancellation(cancelled)?;
            let mut column_scale = 0.0_f64;
            for row in 0..rows {
                if row & 1023 == 0 {
                    check_cancellation(cancelled)?;
                }
                column_scale = column_scale.hypot(self.data[row * cols + col]);
            }
            if !column_scale.is_finite() {
                return Err(LinalgError::NonFiniteIntermediate { row: 0, col });
            }
            if column_scale == 0.0 {
                return Err(LinalgError::RankDeficient {
                    column: col,
                    estimated_rank: col,
                });
            }
            column_scales[col] = column_scale;
            for row in 0..rows {
                if row & 1023 == 0 {
                    check_cancellation(cancelled)?;
                }
                let index = row * cols + col;
                r_work.data[index] = self.data[index] / column_scale;
            }
        }

        let scale = r_work.frobenius_norm_cancellable(cancelled)?;
        if !scale.is_finite() {
            return Err(LinalgError::NonFiniteIntermediate { row: 0, col: 0 });
        }
        let tolerance = f64::EPSILON * rows.max(cols) as f64 * scale;
        let mut reflector_head = zero_vector(cols, cancelled)?;
        let mut reflector_beta = zero_vector(cols, cancelled)?;

        for column in 0..cols {
            check_cancellation(cancelled)?;
            let mut column_norm = 0.0_f64;
            for row in column..rows {
                if row & 1023 == 0 {
                    check_cancellation(cancelled)?;
                }
                column_norm = column_norm.hypot(r_work.data[row * cols + column]);
            }
            if !column_norm.is_finite() {
                return Err(LinalgError::NonFiniteIntermediate {
                    row: column,
                    col: column,
                });
            }
            if column_norm <= tolerance {
                return Err(LinalgError::RankDeficient {
                    column,
                    estimated_rank: column,
                });
            }

            let diagonal = r_work.data[column * cols + column];
            let sign = if diagonal >= 0.0 { 1.0 } else { -1.0 };
            let head = diagonal / column_norm + sign;
            let mut reflector_norm_sq = head * head;

            // Store the normalized reflector tail below the diagonal. Those
            // entries are no longer part of the upper-triangular R factor.
            for row in column + 1..rows {
                if row & 1023 == 0 {
                    check_cancellation(cancelled)?;
                }
                let index = row * cols + column;
                let tail = r_work.data[index] / column_norm;
                r_work.data[index] = tail;
                reflector_norm_sq += tail * tail;
            }
            if !reflector_norm_sq.is_finite() || reflector_norm_sq <= 0.0 {
                return Err(LinalgError::NonFiniteIntermediate {
                    row: column,
                    col: column,
                });
            }

            let beta = 2.0 / reflector_norm_sq;
            let alpha = -sign * column_norm;
            reflector_head[column] = head;
            reflector_beta[column] = beta;

            // Apply the reflector to the remaining columns of R.
            for target_col in column + 1..cols {
                check_cancellation(cancelled)?;
                let mut dot = head * r_work.data[column * cols + target_col];
                for row in column + 1..rows {
                    if row & 1023 == 0 {
                        check_cancellation(cancelled)?;
                    }
                    dot += r_work.data[row * cols + column] * r_work.data[row * cols + target_col];
                }
                let factor = beta * dot;
                let top_index = column * cols + target_col;
                r_work.data[top_index] -= factor * head;
                if !r_work.data[top_index].is_finite() {
                    return Err(LinalgError::NonFiniteIntermediate {
                        row: column,
                        col: target_col,
                    });
                }
                for row in column + 1..rows {
                    if row & 1023 == 0 {
                        check_cancellation(cancelled)?;
                    }
                    let index = row * cols + target_col;
                    r_work.data[index] -= factor * r_work.data[row * cols + column];
                    if !r_work.data[index].is_finite() {
                        return Err(LinalgError::NonFiniteIntermediate {
                            row,
                            col: target_col,
                        });
                    }
                }
            }
            r_work.data[column * cols + column] = alpha;
        }

        // Q = H_0 H_1 ... H_(n-1). Starting from the first n columns of I,
        // apply the stored reflectors from right to left to obtain thin Q.
        let mut q = Self::zeros_cancellable(rows, cols, cancelled)?;
        for i in 0..cols {
            check_cancellation(cancelled)?;
            q.data[i * cols + i] = 1.0;
        }
        for column in (0..cols).rev() {
            check_cancellation(cancelled)?;
            let head = reflector_head[column];
            let beta = reflector_beta[column];
            for target_col in 0..cols {
                check_cancellation(cancelled)?;
                let mut dot = head * q.data[column * cols + target_col];
                for row in column + 1..rows {
                    if row & 1023 == 0 {
                        check_cancellation(cancelled)?;
                    }
                    dot += r_work.data[row * cols + column] * q.data[row * cols + target_col];
                }
                let factor = beta * dot;
                let top_index = column * cols + target_col;
                q.data[top_index] -= factor * head;
                if !q.data[top_index].is_finite() {
                    return Err(LinalgError::NonFiniteIntermediate {
                        row: column,
                        col: target_col,
                    });
                }
                for row in column + 1..rows {
                    if row & 1023 == 0 {
                        check_cancellation(cancelled)?;
                    }
                    let index = row * cols + target_col;
                    q.data[index] -= factor * r_work.data[row * cols + column];
                    if !q.data[index].is_finite() {
                        return Err(LinalgError::NonFiniteIntermediate {
                            row,
                            col: target_col,
                        });
                    }
                }
            }
        }

        let mut r = Self::zeros_cancellable(cols, cols, cancelled)?;
        for row in 0..cols {
            check_cancellation(cancelled)?;
            for col in row..cols {
                if col & 1023 == 0 {
                    check_cancellation(cancelled)?;
                }
                let value = r_work.data[row * cols + col] * column_scales[col];
                if !value.is_finite() {
                    return Err(LinalgError::NonFiniteIntermediate { row, col });
                }
                r.data[row * cols + col] = value;
            }
        }
        check_cancellation(cancelled)?;
        Ok(QrDecomposition { q, r })
    }

    /// Solves the full-column-rank least-squares problem `min ||Ax - b||₂`
    /// using thin Householder QR and backward substitution.
    pub fn solve_least_squares(&self, rhs: &[f64]) -> Result<Vec<f64>, LinalgError> {
        self.solve_least_squares_inner(rhs, None)
    }

    /// Solves a least-squares system while checking a shared cancellation flag
    /// in validation, QR, projection, and back-substitution loops.
    pub fn solve_least_squares_cancellable(
        &self,
        rhs: &[f64],
        cancelled: &AtomicBool,
    ) -> Result<Vec<f64>, LinalgError> {
        self.solve_least_squares_inner(rhs, Some(cancelled))
    }

    /// Solves a least-squares system and returns the per-coefficient factors
    /// `sqrt(diag((AᵀA)⁻¹))` used to scale residual standard errors.
    ///
    /// The factors are computed from the triangular `R` factor, not normal
    /// equations. They align with the returned coefficient vector.
    pub fn solve_least_squares_with_standard_error_factors(
        &self,
        rhs: &[f64],
    ) -> Result<(Vec<f64>, Vec<f64>), LinalgError> {
        self.solve_least_squares_with_standard_error_factors_inner(rhs, None)
    }

    /// Cancellable version of
    /// [`solve_least_squares_with_standard_error_factors`].
    pub fn solve_least_squares_with_standard_error_factors_cancellable(
        &self,
        rhs: &[f64],
        cancelled: &AtomicBool,
    ) -> Result<(Vec<f64>, Vec<f64>), LinalgError> {
        self.solve_least_squares_with_standard_error_factors_inner(rhs, Some(cancelled))
    }

    /// Solves a least-squares system and returns standard-error factors after
    /// a linear change of coefficient basis.
    ///
    /// The first returned vector contains coefficients in this matrix's
    /// original column basis. `coefficient_transform` maps those coefficients
    /// to the reported basis; the second vector contains the corresponding
    /// factors `sqrt(diag(T (AᵀA)⁻¹ Tᵀ))`. Two residual-correction steps are
    /// applied in the matrix's basis with product- and sum-error compensation.
    pub fn solve_least_squares_with_standard_error_factors_for_transform(
        &self,
        rhs: &[f64],
        coefficient_transform: &Self,
    ) -> Result<(Vec<f64>, Vec<f64>), LinalgError> {
        self.solve_least_squares_with_standard_error_factors_for_transform_inner(
            rhs,
            coefficient_transform,
            None,
        )
    }

    /// Cancellable version of
    /// [`solve_least_squares_with_standard_error_factors_for_transform`].
    pub fn solve_least_squares_with_standard_error_factors_for_transform_cancellable(
        &self,
        rhs: &[f64],
        coefficient_transform: &Self,
        cancelled: &AtomicBool,
    ) -> Result<(Vec<f64>, Vec<f64>), LinalgError> {
        self.solve_least_squares_with_standard_error_factors_for_transform_inner(
            rhs,
            coefficient_transform,
            Some(cancelled),
        )
    }

    fn solve_least_squares_inner(
        &self,
        rhs: &[f64],
        cancelled: Option<&AtomicBool>,
    ) -> Result<Vec<f64>, LinalgError> {
        self.validate_rhs(rhs, cancelled)?;
        let qr = self.qr_decompose_inner(cancelled)?;
        Self::solve_from_qr(&qr, rhs, cancelled)
    }

    fn solve_least_squares_with_standard_error_factors_inner(
        &self,
        rhs: &[f64],
        cancelled: Option<&AtomicBool>,
    ) -> Result<(Vec<f64>, Vec<f64>), LinalgError> {
        self.validate_rhs(rhs, cancelled)?;
        let qr = self.qr_decompose_inner(cancelled)?;
        let coefficients = Self::solve_from_qr(&qr, rhs, cancelled)?;
        let standard_error_factors = Self::standard_error_factors(&qr.r, cancelled)?;
        Ok((coefficients, standard_error_factors))
    }

    fn solve_least_squares_with_standard_error_factors_for_transform_inner(
        &self,
        rhs: &[f64],
        coefficient_transform: &Self,
        cancelled: Option<&AtomicBool>,
    ) -> Result<(Vec<f64>, Vec<f64>), LinalgError> {
        self.validate_rhs(rhs, cancelled)?;
        if coefficient_transform.cols != self.cols {
            return Err(LinalgError::DimensionMismatch {
                left_cols: coefficient_transform.cols,
                right_rows: self.cols,
            });
        }
        coefficient_transform.validate_finite(cancelled)?;

        let qr = self.qr_decompose_inner(cancelled)?;
        let mut coefficients = Self::solve_from_qr(&qr, rhs, cancelled)?;
        let mut residual = zero_vector(self.rows, cancelled)?;

        // Residual corrections recover digits lost when the design is
        // moderately ill-conditioned, without changing the factorization or
        // forming normal equations. The correction is solved in the same
        // centered/scaled column basis as the initial estimate.
        for _ in 0..2 {
            check_cancellation(cancelled)?;
            for row in 0..self.rows {
                if row & 1023 == 0 {
                    check_cancellation(cancelled)?;
                }
                let mut fitted = 0.0_f64;
                let mut compensation = 0.0_f64;
                for col in 0..self.cols {
                    if col & 1023 == 0 {
                        check_cancellation(cancelled)?;
                    }
                    let design_value = self.data[row * self.cols + col];
                    let product = design_value * coefficients[col];
                    if !product.is_finite() {
                        return Err(LinalgError::NonFiniteIntermediate { row, col });
                    }
                    let product_error = design_value.mul_add(coefficients[col], -product);
                    if !product_error.is_finite() {
                        return Err(LinalgError::NonFiniteIntermediate { row, col });
                    }
                    compensated_add(&mut fitted, &mut compensation, product, row, col)?;
                    compensated_add(&mut fitted, &mut compensation, product_error, row, col)?;
                }
                let fitted = fitted + compensation;
                if !fitted.is_finite() {
                    return Err(LinalgError::NonFiniteIntermediate { row, col: 0 });
                }
                let value = rhs[row] - fitted;
                if !value.is_finite() {
                    return Err(LinalgError::NonFiniteIntermediate { row, col: 0 });
                }
                residual[row] = value;
            }

            let correction = Self::solve_from_qr(&qr, &residual, cancelled)?;
            for (column, (coefficient, correction)) in
                coefficients.iter_mut().zip(correction).enumerate()
            {
                if column & 1023 == 0 {
                    check_cancellation(cancelled)?;
                }
                *coefficient += correction;
                if !coefficient.is_finite() {
                    return Err(LinalgError::NonFiniteIntermediate {
                        row: column,
                        col: 0,
                    });
                }
            }
        }

        let inverse_r = Self::inverse_upper_triangular(&qr.r, cancelled)?;
        let standard_error_factors = Self::standard_error_factors_for_transform(
            coefficient_transform,
            &inverse_r,
            cancelled,
        )?;
        check_cancellation(cancelled)?;
        Ok((coefficients, standard_error_factors))
    }

    fn validate_rhs(&self, rhs: &[f64], cancelled: Option<&AtomicBool>) -> Result<(), LinalgError> {
        check_cancellation(cancelled)?;
        if rhs.len() != self.rows {
            return Err(LinalgError::VectorLengthMismatch {
                expected: self.rows,
                actual: rhs.len(),
            });
        }
        for (row, value) in rhs.iter().enumerate() {
            if row & 1023 == 0 {
                check_cancellation(cancelled)?;
            }
            if !value.is_finite() {
                return Err(LinalgError::NonFiniteInput { row, col: 0 });
            }
        }
        Ok(())
    }

    fn solve_from_qr(
        qr: &QrDecomposition,
        rhs: &[f64],
        cancelled: Option<&AtomicBool>,
    ) -> Result<Vec<f64>, LinalgError> {
        let columns = qr.r.cols;
        let mut projected = zero_vector(columns, cancelled)?;
        for (col, projected_value) in projected.iter_mut().enumerate() {
            check_cancellation(cancelled)?;
            let mut value = 0.0;
            for (row, rhs_value) in rhs.iter().enumerate() {
                if row & 1023 == 0 {
                    check_cancellation(cancelled)?;
                }
                value += qr.q.data[row * columns + col] * rhs_value;
            }
            if !value.is_finite() {
                return Err(LinalgError::NonFiniteIntermediate { row: 0, col });
            }
            *projected_value = value;
        }

        let mut solution = zero_vector(columns, cancelled)?;
        for row in (0..columns).rev() {
            check_cancellation(cancelled)?;
            let mut value = projected[row];
            for col in row + 1..columns {
                if col & 1023 == 0 {
                    check_cancellation(cancelled)?;
                }
                value -= qr.r.data[row * columns + col] * solution[col];
            }
            let diagonal = qr.r.data[row * columns + row];
            if !diagonal.is_finite() || diagonal == 0.0 {
                return Err(LinalgError::RankDeficient {
                    column: row,
                    estimated_rank: row,
                });
            }
            solution[row] = value / diagonal;
            if !solution[row].is_finite() {
                return Err(LinalgError::NonFiniteIntermediate { row, col: 0 });
            }
        }
        check_cancellation(cancelled)?;
        Ok(solution)
    }

    fn standard_error_factors(
        r: &Self,
        cancelled: Option<&AtomicBool>,
    ) -> Result<Vec<f64>, LinalgError> {
        let inverse_r = Self::inverse_upper_triangular(r, cancelled)?;
        let mut factors = zero_vector(r.rows, cancelled)?;
        for (row, factor) in factors.iter_mut().enumerate() {
            check_cancellation(cancelled)?;
            let mut row_norm = 0.0_f64;
            for col in 0..r.cols {
                if col & 1023 == 0 {
                    check_cancellation(cancelled)?;
                }
                row_norm = row_norm.hypot(inverse_r.data[row * r.cols + col]);
            }
            if !row_norm.is_finite() {
                return Err(LinalgError::NonFiniteIntermediate { row, col: 0 });
            }
            *factor = row_norm;
        }
        Ok(factors)
    }

    fn inverse_upper_triangular(
        r: &Self,
        cancelled: Option<&AtomicBool>,
    ) -> Result<Self, LinalgError> {
        let order = r.rows;
        let mut inverse_r = Self::zeros_cancellable(order, order, cancelled)?;
        for column in 0..order {
            check_cancellation(cancelled)?;
            for row in (0..order).rev() {
                check_cancellation(cancelled)?;
                let mut value = if row == column { 1.0 } else { 0.0 };
                for upper_col in row + 1..order {
                    if upper_col & 1023 == 0 {
                        check_cancellation(cancelled)?;
                    }
                    value -= r.data[row * order + upper_col]
                        * inverse_r.data[upper_col * order + column];
                }
                let diagonal = r.data[row * order + row];
                if !diagonal.is_finite() || diagonal == 0.0 {
                    return Err(LinalgError::RankDeficient {
                        column: row,
                        estimated_rank: row,
                    });
                }
                let inverse_value = value / diagonal;
                if !inverse_value.is_finite() {
                    return Err(LinalgError::NonFiniteIntermediate { row, col: column });
                }
                inverse_r.data[row * order + column] = inverse_value;
            }
        }
        Ok(inverse_r)
    }

    fn standard_error_factors_for_transform(
        coefficient_transform: &Self,
        inverse_r: &Self,
        cancelled: Option<&AtomicBool>,
    ) -> Result<Vec<f64>, LinalgError> {
        let mut factors = zero_vector(coefficient_transform.rows, cancelled)?;
        for (output_row, factor) in factors.iter_mut().enumerate() {
            check_cancellation(cancelled)?;
            let mut transformed_row_norm = 0.0_f64;
            for inverse_col in 0..inverse_r.cols {
                if inverse_col & 1023 == 0 {
                    check_cancellation(cancelled)?;
                }
                let mut value = 0.0_f64;
                let mut compensation = 0.0_f64;
                for basis_row in 0..coefficient_transform.cols {
                    if basis_row & 1023 == 0 {
                        check_cancellation(cancelled)?;
                    }
                    let product = coefficient_transform.data
                        [output_row * coefficient_transform.cols + basis_row]
                        * inverse_r.data[basis_row * inverse_r.cols + inverse_col];
                    if !product.is_finite() {
                        return Err(LinalgError::NonFiniteIntermediate {
                            row: output_row,
                            col: inverse_col,
                        });
                    }
                    let adjusted = product - compensation;
                    let next = value + adjusted;
                    compensation = (next - value) - adjusted;
                    value = next;
                }
                if !value.is_finite() {
                    return Err(LinalgError::NonFiniteIntermediate {
                        row: output_row,
                        col: inverse_col,
                    });
                }
                transformed_row_norm = transformed_row_norm.hypot(value);
            }
            if !transformed_row_norm.is_finite() {
                return Err(LinalgError::NonFiniteIntermediate {
                    row: output_row,
                    col: 0,
                });
            }
            *factor = transformed_row_norm;
        }
        Ok(factors)
    }

    fn frobenius_norm_cancellable(
        &self,
        cancelled: Option<&AtomicBool>,
    ) -> Result<f64, LinalgError> {
        let mut norm = 0.0_f64;
        for (index, value) in self.data.iter().enumerate() {
            if index & 1023 == 0 {
                check_cancellation(cancelled)?;
            }
            norm = norm.hypot(*value);
        }
        Ok(norm)
    }

    fn validate_finite(&self, cancelled: Option<&AtomicBool>) -> Result<(), LinalgError> {
        for (index, value) in self.data.iter().enumerate() {
            if index & 1023 == 0 {
                check_cancellation(cancelled)?;
            }
            if !value.is_finite() {
                return Err(LinalgError::NonFiniteInput {
                    row: index / self.cols.max(1),
                    col: index % self.cols.max(1),
                });
            }
        }
        Ok(())
    }
}

fn check_cancellation(cancelled: Option<&AtomicBool>) -> Result<(), LinalgError> {
    if cancelled.is_some_and(|flag| flag.load(Ordering::Acquire)) {
        Err(LinalgError::Cancelled)
    } else {
        Ok(())
    }
}

fn check_tolerance(tolerance: Option<f64>) -> Result<(), LinalgError> {
    let rejected = tolerance.is_some_and(|threshold| !threshold.is_finite() || threshold < 0.0);
    if rejected {
        Err(LinalgError::InvalidTolerance)
    } else {
        Ok(())
    }
}

fn compensated_add(
    sum: &mut f64,
    compensation: &mut f64,
    value: f64,
    row: usize,
    col: usize,
) -> Result<(), LinalgError> {
    let next = *sum + value;
    if !next.is_finite() {
        return Err(LinalgError::NonFiniteIntermediate { row, col });
    }
    let error = if (*sum).abs() >= value.abs() {
        (*sum - next) + value
    } else {
        (value - next) + *sum
    };
    let next_compensation = *compensation + error;
    if !next_compensation.is_finite() {
        return Err(LinalgError::NonFiniteIntermediate { row, col });
    }
    *sum = next;
    *compensation = next_compensation;
    Ok(())
}

/// Thin QR factors. `q` is `m x n`; `r` is `n x n`.
#[derive(Debug, Clone, PartialEq)]
pub struct QrDecomposition {
    pub q: Matrix,
    pub r: Matrix,
}

/// Lower-triangular Cholesky factor of a symmetric positive-definite matrix.
///
/// `A = L Lᵀ` with `L` lower triangular. Keeping the factor (rather than the
/// inverse) lets variance and covariance computations use forward and backward
/// substitution, which is both cheaper and numerically safer than forming an
/// inverse explicitly.
#[derive(Debug, Clone, PartialEq)]
pub struct CholeskyDecomposition {
    pub lower: Matrix,
}

impl CholeskyDecomposition {
    /// Solves `A x = b` through forward substitution on `L` and backward
    /// substitution on `Lᵀ`.
    ///
    /// The triangular solves never form an inverse and never square the
    /// condition number beyond what a triangular substitution already costs.
    pub fn solve(&self, rhs: &[f64]) -> Result<Vec<f64>, LinalgError> {
        let order = self.lower.rows;
        if rhs.len() != order {
            return Err(LinalgError::VectorLengthMismatch {
                expected: order,
                actual: rhs.len(),
            });
        }
        for (row, value) in rhs.iter().enumerate() {
            if !value.is_finite() {
                return Err(LinalgError::NonFiniteInput { row, col: 0 });
            }
        }
        let mut intermediate = vec![0.0_f64; order];
        for row in 0..order {
            let mut sum = rhs[row];
            for col in 0..row {
                sum -= self.lower.data[row * order + col] * intermediate[col];
            }
            intermediate[row] = sum / self.lower.data[row * order + row];
        }
        let mut solution = vec![0.0_f64; order];
        for row in (0..order).rev() {
            let mut sum = intermediate[row];
            for col in (row + 1)..order {
                sum -= self.lower.data[col * order + row] * solution[col];
            }
            solution[row] = sum / self.lower.data[row * order + row];
        }
        Ok(solution)
    }
}

impl Matrix {
    /// Factors a symmetric positive-definite matrix as `A = L Lᵀ`.
    ///
    /// Symmetry is required up to a scale-aware tolerance (`64 · ε · n · max|A|`),
    /// because accumulated rounding in a Gram matrix such as `XᵀX` can leave
    /// the two triangles unequal in the last bits. Positive definiteness is
    /// checked pivot by pivot: a non-positive or non-finite pivot is reported
    /// with its index instead of yielding a factor with a negative or NaN
    /// diagonal. No pivoting is performed, so the factorization targets
    /// well-conditioned Gram matrices rather than arbitrary indefinite input.
    pub fn cholesky_decompose(&self) -> Result<CholeskyDecomposition, LinalgError> {
        self.cholesky_decompose_inner(None)
    }

    /// Cancellable version of [`cholesky_decompose`](Self::cholesky_decompose).
    pub fn cholesky_decompose_cancellable(
        &self,
        cancelled: &AtomicBool,
    ) -> Result<CholeskyDecomposition, LinalgError> {
        self.cholesky_decompose_inner(Some(cancelled))
    }

    fn cholesky_decompose_inner(
        &self,
        cancelled: Option<&AtomicBool>,
    ) -> Result<CholeskyDecomposition, LinalgError> {
        check_cancellation(cancelled)?;
        if self.rows != self.cols {
            return Err(LinalgError::NotSquare {
                rows: self.rows,
                cols: self.cols,
            });
        }
        self.validate_finite(cancelled)?;
        let order = self.rows;
        let mut scale = 0.0_f64;
        for (index, value) in self.data.iter().enumerate() {
            if index & 1023 == 0 {
                check_cancellation(cancelled)?;
            }
            scale = scale.max(value.abs());
        }
        let symmetry_tolerance = 64.0 * f64::EPSILON * scale.max(1.0) * order as f64;
        for row in 0..order {
            for col in (row + 1)..order {
                let difference = self.data[row * order + col] - self.data[col * order + row];
                if difference.abs() > symmetry_tolerance {
                    return Err(LinalgError::NotSymmetric { row, col });
                }
            }
        }
        let mut lower = Self::zeros_cancellable(order, order, cancelled)?;
        for row in 0..order {
            check_cancellation(cancelled)?;
            for col in 0..=row {
                let mut sum = self.data[row * order + col];
                for shared in 0..col {
                    sum -= lower.data[row * order + shared] * lower.data[col * order + shared];
                }
                if col == row {
                    if sum <= 0.0 || sum.is_nan() {
                        return Err(LinalgError::NotPositiveDefinite { pivot: row });
                    }
                    lower.data[row * order + col] = sum.sqrt();
                } else {
                    let diagonal = lower.data[col * order + col];
                    lower.data[row * order + col] = sum / diagonal;
                }
            }
        }
        check_cancellation(cancelled)?;
        Ok(CholeskyDecomposition { lower })
    }
}

/// Eigenvalues and eigenvectors of a real symmetric matrix.
///
/// `values` is sorted in descending order and `vectors` holds the matching
/// eigenvectors as columns, so `A v_k = λ_k v_k` and `V` is orthonormal.
#[derive(Debug, Clone, PartialEq)]
pub struct EigenDecomposition {
    pub values: Vec<f64>,
    pub vectors: Matrix,
}

impl Matrix {
    /// Diagonalizes a real symmetric matrix with the cyclic Jacobi method.
    ///
    /// Jacobi keeps the accumulated eigenvector matrix orthonormal and reduces
    /// the off-diagonal mass quadratically, so the residual `‖Av − λv‖∞` stays
    /// small even for clustered eigenvalues, where power iteration and
    /// deflation lose orthogonality. Eigenvalues are returned in descending
    /// order with their eigenvectors as matching columns.
    ///
    /// Symmetry is required up to the same scale-aware tolerance as
    /// [`cholesky_decompose`](Self::cholesky_decompose), and the input is then
    /// symmetrized exactly so a one-sided rounding difference cannot grow.
    pub fn eigen_symmetric(&self) -> Result<EigenDecomposition, LinalgError> {
        self.eigen_symmetric_inner(None)
    }

    /// Cancellable version of [`eigen_symmetric`](Self::eigen_symmetric). The
    /// flag is observed between rotations, so cancellation is bounded by one
    /// sweep of `O(n²)` work rather than by the whole decomposition.
    pub fn eigen_symmetric_cancellable(
        &self,
        cancelled: &AtomicBool,
    ) -> Result<EigenDecomposition, LinalgError> {
        self.eigen_symmetric_inner(Some(cancelled))
    }

    fn eigen_symmetric_inner(
        &self,
        cancelled: Option<&AtomicBool>,
    ) -> Result<EigenDecomposition, LinalgError> {
        check_cancellation(cancelled)?;
        if self.rows != self.cols {
            return Err(LinalgError::NotSquare {
                rows: self.rows,
                cols: self.cols,
            });
        }
        self.validate_finite(cancelled)?;
        let order = self.rows;
        let mut scale = 0.0_f64;
        for (index, value) in self.data.iter().enumerate() {
            if index & 1023 == 0 {
                check_cancellation(cancelled)?;
            }
            scale = scale.max(value.abs());
        }
        let symmetry_tolerance = 64.0 * f64::EPSILON * scale.max(1.0) * order as f64;
        for row in 0..order {
            for col in (row + 1)..order {
                let difference = self.data[row * order + col] - self.data[col * order + row];
                if difference.abs() > symmetry_tolerance {
                    return Err(LinalgError::NotSymmetric { row, col });
                }
            }
        }
        let mut working = self.data.clone();
        for row in 0..order {
            for col in (row + 1)..order {
                let mean = 0.5 * (working[row * order + col] + working[col * order + row]);
                working[row * order + col] = mean;
                working[col * order + row] = mean;
            }
        }
        let mut vectors = Self::identity(order)?;
        // A rotation is skipped once the off-diagonal entry has reached the
        // resolution of the largest entry; sweeping further would only recycle
        // rounding noise into the factors.
        let threshold = f64::EPSILON * scale.max(1.0);
        let max_sweeps = 64usize;
        let mut sweeps_used = 0usize;
        for sweep in 0..max_sweeps {
            check_cancellation(cancelled)?;
            sweeps_used = sweep + 1;
            let mut rotated = false;
            for pivot in 0..order {
                for other in (pivot + 1)..order {
                    let off_diagonal = working[pivot * order + other];
                    if off_diagonal.abs() <= threshold {
                        continue;
                    }
                    rotated = true;
                    let gap = working[other * order + other] - working[pivot * order + pivot];
                    let theta = gap / (2.0 * off_diagonal);
                    let sign = if theta >= 0.0 { 1.0 } else { -1.0 };
                    let tangent = sign / (theta.abs().hypot(1.0) + theta.abs());
                    let cosine = 1.0 / (tangent * tangent + 1.0).sqrt();
                    let sine = tangent * cosine;
                    for index in 0..order {
                        if index == pivot || index == other {
                            continue;
                        }
                        if index & 1023 == 0 {
                            check_cancellation(cancelled)?;
                        }
                        let left = working[index * order + pivot];
                        let right = working[index * order + other];
                        working[index * order + pivot] = cosine * left - sine * right;
                        working[pivot * order + index] = working[index * order + pivot];
                        working[index * order + other] = sine * left + cosine * right;
                        working[other * order + index] = working[index * order + other];
                    }
                    working[pivot * order + pivot] -= tangent * off_diagonal;
                    working[other * order + other] += tangent * off_diagonal;
                    working[pivot * order + other] = 0.0;
                    working[other * order + pivot] = 0.0;
                    for index in 0..order {
                        let left = vectors.data[index * order + pivot];
                        let right = vectors.data[index * order + other];
                        vectors.data[index * order + pivot] = cosine * left - sine * right;
                        vectors.data[index * order + other] = sine * left + cosine * right;
                    }
                }
            }
            if !rotated {
                break;
            }
        }
        let mut largest_remaining = 0.0_f64;
        for row in 0..order {
            for col in (row + 1)..order {
                largest_remaining = largest_remaining.max(working[row * order + col].abs());
            }
        }
        if largest_remaining > threshold {
            return Err(LinalgError::NotConverged {
                sweeps: sweeps_used,
            });
        }
        let mut indices = (0..order).collect::<Vec<_>>();
        indices.sort_by(|left, right| {
            let left_value = working[*left * order + *left];
            let right_value = working[*right * order + *right];
            right_value
                .partial_cmp(&left_value)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(left.cmp(right))
        });
        let mut values = Vec::with_capacity(order);
        let mut sorted_vectors = Self::zeros(order, order)?;
        for (target, source) in indices.iter().enumerate() {
            let source = *source;
            values.push(working[source * order + source]);
            for row in 0..order {
                sorted_vectors.data[row * order + target] = vectors.data[row * order + source];
            }
        }
        check_cancellation(cancelled)?;
        Ok(EigenDecomposition {
            values,
            vectors: sorted_vectors,
        })
    }
}

/// Thin singular value decomposition of a general real matrix.
///
/// `A = U diag(singular_values) Vᵀ`, where `left_vectors` is `m x k` and
/// `right_vectors` is `n x k`, both with orthonormal columns and
/// `k = min(m, n)`. Singular values are sorted in descending order. Columns of
/// `U` beyond the estimated numerical rank are completed from the canonical
/// basis so that `U` stays orthonormal: for rank-deficient input the
/// reconstruction holds up to the rank tolerance rather than exactly.
#[derive(Debug, Clone, PartialEq)]
pub struct SvdDecomposition {
    pub singular_values: Vec<f64>,
    pub left_vectors: Matrix,
    pub right_vectors: Matrix,
}

impl Matrix {
    /// Computes the thin SVD with the one-sided Jacobi (Hestenes) method.
    ///
    /// Rotations are applied to pairs of columns until they are orthogonal; the
    /// final column norms are the singular values and the accumulated product
    /// of rotations spans the right singular subspace. The method keeps the
    /// computed vectors orthonormal by construction and resolves small
    /// singular values to high relative accuracy, which neither power iteration
    /// nor an explicit `AᵀA` Gram matrix can promise: squaring the matrix
    /// squares its condition number.
    ///
    /// A wide input (`m < n`) is decomposed through its transpose and the two
    /// vector sets are exchanged afterwards, so the swept columns always live in
    /// the longer space. Convergence fails with
    /// [`LinalgError::NotConverged`] instead of returning a partial basis.
    pub fn svd(&self) -> Result<SvdDecomposition, LinalgError> {
        self.svd_inner(None)
    }

    /// Cancellable version of [`svd`](Self::svd). The flag is observed between
    /// column pairs, so cancellation costs at most one sweep of work.
    pub fn svd_cancellable(&self, cancelled: &AtomicBool) -> Result<SvdDecomposition, LinalgError> {
        self.svd_inner(Some(cancelled))
    }

    fn svd_inner(&self, cancelled: Option<&AtomicBool>) -> Result<SvdDecomposition, LinalgError> {
        check_cancellation(cancelled)?;
        self.validate_finite(cancelled)?;
        let rows = self.rows;
        let cols = self.cols;
        let order = rows.min(cols);
        if order == 0 {
            return Ok(SvdDecomposition {
                singular_values: Vec::new(),
                left_vectors: Self::zeros_cancellable(rows, 0, cancelled)?,
                right_vectors: Self::zeros_cancellable(cols, 0, cancelled)?,
            });
        }
        let transposed = rows < cols;
        let work_rows = rows.max(cols);
        let mut working = Self::zeros_cancellable(work_rows, order, cancelled)?;
        for row in 0..rows {
            for col in 0..cols {
                if col & 1023 == 0 {
                    check_cancellation(cancelled)?;
                }
                let value = self.data[row * cols + col];
                let target = if transposed {
                    col * order + row
                } else {
                    row * order + col
                };
                working.data[target] = value;
            }
        }
        let mut rotations = Self::identity(order)?;
        // A pair counts as orthogonal once the normalized inner product has
        // decayed to a few ulp; rotating further would only recycle rounding
        // noise into the factors and never terminate.
        let orthogonality_tolerance = 8.0 * f64::EPSILON;
        let max_sweeps = 64usize;
        let mut converged = false;
        for _ in 0..max_sweeps {
            check_cancellation(cancelled)?;
            let mut rotated = false;
            for pivot in 0..order {
                for other in (pivot + 1)..order {
                    let mut first_norm = 0.0_f64;
                    let mut second_norm = 0.0_f64;
                    let mut cross = 0.0_f64;
                    for index in 0..work_rows {
                        if index & 1023 == 0 {
                            check_cancellation(cancelled)?;
                        }
                        let left = working.data[index * order + pivot];
                        let right = working.data[index * order + other];
                        first_norm += left * left;
                        second_norm += right * right;
                        cross += left * right;
                    }
                    if first_norm <= 0.0 || second_norm <= 0.0 {
                        continue;
                    }
                    let correlation = cross.abs() / (first_norm * second_norm).sqrt();
                    if !correlation.is_finite() || correlation <= orthogonality_tolerance {
                        continue;
                    }
                    rotated = true;
                    let zeta = (second_norm - first_norm) / (2.0 * cross);
                    let sign = if zeta >= 0.0 { 1.0 } else { -1.0 };
                    let tangent = sign / (zeta.abs().hypot(1.0) + zeta.abs());
                    let cosine = 1.0 / (tangent * tangent + 1.0).sqrt();
                    let sine = tangent * cosine;
                    for index in 0..work_rows {
                        if index & 1023 == 0 {
                            check_cancellation(cancelled)?;
                        }
                        let left = working.data[index * order + pivot];
                        let right = working.data[index * order + other];
                        working.data[index * order + pivot] = cosine * left - sine * right;
                        working.data[index * order + other] = sine * left + cosine * right;
                    }
                    for index in 0..order {
                        let left = rotations.data[index * order + pivot];
                        let right = rotations.data[index * order + other];
                        rotations.data[index * order + pivot] = cosine * left - sine * right;
                        rotations.data[index * order + other] = sine * left + cosine * right;
                    }
                }
            }
            if !rotated {
                converged = true;
                break;
            }
        }
        if !converged {
            return Err(LinalgError::NotConverged { sweeps: max_sweeps });
        }
        let mut norms = Vec::new();
        norms
            .try_reserve_exact(order)
            .map_err(|_| LinalgError::AllocationFailed)?;
        for column in 0..order {
            let mut norm = 0.0_f64;
            for index in 0..work_rows {
                if index & 1023 == 0 {
                    check_cancellation(cancelled)?;
                }
                norm = norm.hypot(working.data[index * order + column]);
            }
            if !norm.is_finite() {
                return Err(LinalgError::NonFiniteIntermediate {
                    row: 0,
                    col: column,
                });
            }
            norms.push(norm);
        }
        let largest = norms.iter().copied().fold(0.0_f64, f64::max);
        let rank_tolerance = f64::EPSILON * work_rows as f64 * largest;
        let rank = norms
            .iter()
            .filter(|value| **value > rank_tolerance)
            .count();
        let mut indices = (0..order).collect::<Vec<_>>();
        indices.sort_by(|left, right| {
            let left_value = norms[*left];
            let right_value = norms[*right];
            right_value
                .partial_cmp(&left_value)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(left.cmp(right))
        });
        let mut left_vectors = Self::zeros_cancellable(work_rows, order, cancelled)?;
        let mut right_vectors = Self::zeros_cancellable(order, order, cancelled)?;
        for (target, source) in indices.iter().enumerate() {
            for row in 0..order {
                if row & 1023 == 0 {
                    check_cancellation(cancelled)?;
                }
                right_vectors.data[row * order + target] = rotations.data[row * order + *source];
            }
        }
        for target in 0..rank {
            let source = indices[target];
            let norm = norms[source];
            for row in 0..work_rows {
                if row & 1023 == 0 {
                    check_cancellation(cancelled)?;
                }
                left_vectors.data[row * order + target] = working.data[row * order + source] / norm;
            }
        }
        for target in rank..order {
            check_cancellation(cancelled)?;
            let mut basis_index = 0usize;
            let mut completed = false;
            while basis_index < work_rows {
                check_cancellation(cancelled)?;
                let mut candidate = zero_vector(work_rows, cancelled)?;
                candidate[basis_index] = 1.0;
                basis_index += 1;
                for column in 0..target {
                    let mut projection = 0.0_f64;
                    for row in 0..work_rows {
                        if row & 1023 == 0 {
                            check_cancellation(cancelled)?;
                        }
                        projection += candidate[row] * left_vectors.data[row * order + column];
                    }
                    for row in 0..work_rows {
                        candidate[row] -= projection * left_vectors.data[row * order + column];
                    }
                }
                let mut candidate_norm = 0.0_f64;
                for value in candidate.iter() {
                    candidate_norm = candidate_norm.hypot(*value);
                }
                // Half the unit length is the floor for a usable direction; a
                // smaller residual means the candidate duplicates a placed
                // column, so the next canonical vector is tried instead.
                if candidate_norm <= 0.5 {
                    continue;
                }
                for row in 0..work_rows {
                    left_vectors.data[row * order + target] = candidate[row] / candidate_norm;
                }
                completed = true;
                break;
            }
            if !completed {
                // Placed columns are orthonormal up to the sweep tolerance, so
                // the canonical basis always supplies enough directions. A
                // shortfall means the sweeps lost orthonormality.
                return Err(LinalgError::NotConverged { sweeps: max_sweeps });
            }
        }
        let singular_values = indices
            .iter()
            .map(|index| norms[*index])
            .collect::<Vec<f64>>();
        check_cancellation(cancelled)?;
        let (left_vectors, right_vectors) = if transposed {
            (right_vectors, left_vectors)
        } else {
            (left_vectors, right_vectors)
        };
        Ok(SvdDecomposition {
            singular_values,
            left_vectors,
            right_vectors,
        })
    }
}

impl Matrix {
    /// Numerical rank measured by the singular value spectrum.
    ///
    /// A singular value counts as a genuine direction while it stays above
    /// `ε · max(m, n) · σ_max`, the resolution at which entries in these units
    /// can no longer be told apart from rounding noise. Exactly collinear
    /// columns therefore collapse to a zero singular value, while a
    /// perturbation only counts once it rises above that threshold.
    pub fn rank(&self) -> Result<usize, LinalgError> {
        self.rank_inner(None, None)
    }

    /// Numerical rank with an explicit absolute threshold: singular values at
    /// or below `tolerance` are treated as zero, which is how a design that is
    /// nearly singular at a chosen scale is reported as deficient.
    ///
    /// The threshold must be finite and non-negative; anything else is
    /// rejected instead of silently producing a rank from NaN comparisons.
    pub fn rank_with_tolerance(&self, tolerance: f64) -> Result<usize, LinalgError> {
        self.rank_inner(Some(tolerance), None)
    }

    /// Cancellable version of [`rank`](Self::rank); the flag is observed by the
    /// underlying decomposition.
    pub fn rank_cancellable(&self, cancelled: &AtomicBool) -> Result<usize, LinalgError> {
        self.rank_inner(None, Some(cancelled))
    }

    fn rank_inner(
        &self,
        tolerance: Option<f64>,
        cancelled: Option<&AtomicBool>,
    ) -> Result<usize, LinalgError> {
        check_tolerance(tolerance)?;
        let decomposition = self.svd_inner(cancelled)?;
        let threshold = match tolerance {
            Some(threshold) => threshold,
            None => {
                let largest = decomposition
                    .singular_values
                    .first()
                    .copied()
                    .unwrap_or(0.0);
                f64::EPSILON * self.rows.max(self.cols) as f64 * largest
            }
        };
        Ok(decomposition
            .singular_values
            .iter()
            .filter(|value| **value > threshold)
            .count())
    }
}

fn zero_vector(length: usize, cancelled: Option<&AtomicBool>) -> Result<Vec<f64>, LinalgError> {
    check_cancellation(cancelled)?;
    let mut values = Vec::new();
    values
        .try_reserve_exact(length)
        .map_err(|_| LinalgError::AllocationFailed)?;
    for index in 0..length {
        if index & 1023 == 0 {
            check_cancellation(cancelled)?;
        }
        values.push(0.0);
    }
    Ok(values)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Barrier};
    use std::time::{Duration, Instant};

    use proptest::prelude::*;

    use super::{EigenDecomposition, LinalgError, Matrix, SvdDecomposition};

    fn assert_close(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "actual {actual}, expected {expected}, tolerance {tolerance}"
        );
    }

    #[test]
    fn thin_qr_reconstructs_input_and_q_is_orthonormal() {
        let matrix = Matrix::new(4, 2, vec![1.0, 2.0, 2.0, -1.0, 3.0, 0.5, 4.0, 3.0]).unwrap();
        let qr = matrix.qr_decompose().unwrap();
        let reconstructed = qr.q.multiply(&qr.r).unwrap();
        for (actual, expected) in reconstructed.as_slice().iter().zip(matrix.as_slice()) {
            assert_close(*actual, *expected, 1.0e-12);
        }

        let gram = qr.q.transpose().unwrap().multiply(&qr.q).unwrap();
        for row in 0..gram.rows() {
            for col in 0..gram.cols() {
                assert_close(
                    gram.get(row, col).unwrap(),
                    if row == col { 1.0 } else { 0.0 },
                    1.0e-12,
                );
            }
        }
    }

    #[test]
    fn solves_a_known_least_squares_problem() {
        let design = Matrix::new(4, 2, vec![1.0, 1.0, 1.0, 2.0, 1.0, 3.0, 1.0, 4.0]).unwrap();
        let coefficients = design.solve_least_squares(&[6.0, 6.5, 7.0, 7.5]).unwrap();
        assert_close(coefficients[0], 5.5, 1.0e-12);
        assert_close(coefficients[1], 0.5, 1.0e-12);
    }

    #[test]
    fn least_squares_standard_error_factors_match_design_covariance() {
        let design = Matrix::new(4, 2, vec![1.0, 1.0, 1.0, 2.0, 1.0, 3.0, 1.0, 4.0]).unwrap();
        let (coefficients, factors) = design
            .solve_least_squares_with_standard_error_factors(&[6.0, 6.5, 7.0, 7.5])
            .unwrap();
        assert_close(coefficients[0], 5.5, 1.0e-12);
        assert_close(coefficients[1], 0.5, 1.0e-12);
        assert_close(factors[0], 1.5_f64.sqrt(), 1.0e-12);
        assert_close(factors[1], 0.2_f64.sqrt(), 1.0e-12);
    }

    #[test]
    fn transformed_standard_error_factors_match_linear_contrasts() {
        let design = Matrix::new(4, 2, vec![1.0, 1.0, 1.0, 2.0, 1.0, 3.0, 1.0, 4.0]).unwrap();
        let transform = Matrix::new(2, 2, vec![1.0, -2.0, 0.0, 3.0]).unwrap();
        let (basis_coefficients, factors) = design
            .solve_least_squares_with_standard_error_factors_for_transform(
                &[6.0, 6.5, 7.0, 7.5],
                &transform,
            )
            .unwrap();

        assert_close(basis_coefficients[0], 5.5, 1.0e-12);
        assert_close(basis_coefficients[1], 0.5, 1.0e-12);
        assert_close(factors[0], 4.3_f64.sqrt(), 1.0e-12);
        assert_close(factors[1], 1.8_f64.sqrt(), 1.0e-12);
    }

    #[test]
    fn solves_predictors_with_very_different_units() {
        let design = Matrix::new(
            4,
            2,
            vec![1.0e9, 1.0e-9, 1.0e9, 2.0e-9, 1.0e9, 3.0e-9, 1.0e9, 4.0e-9],
        )
        .unwrap();
        let coefficients = design.solve_least_squares(&[2.0, 3.0, 4.0, 5.0]).unwrap();
        assert_close(coefficients[0], 1.0e-9, 1.0e-15);
        assert_close(coefficients[1], 1.0e9, 1.0e-3);
    }

    #[test]
    fn rank_decision_is_stable_for_small_and_large_units() {
        for scale in [1.0e-9, 1.0e9] {
            let design = Matrix::new(
                4,
                2,
                vec![
                    scale,
                    scale,
                    scale,
                    2.0 * scale,
                    scale,
                    3.0 * scale,
                    scale,
                    4.0 * scale,
                ],
            )
            .unwrap();
            let response = [6.0, 6.5, 7.0, 7.5].map(|value| value * scale);
            let coefficients = design.solve_least_squares(&response).unwrap();
            assert_close(coefficients[0], 5.5, 1.0e-6);
            assert_close(coefficients[1], 0.5, 1.0e-6);
        }
    }

    #[test]
    fn rejects_rank_deficient_and_underdetermined_designs() {
        let collinear = Matrix::new(3, 2, vec![1.0, 1.0, 2.0, 2.0, 3.0, 3.0]).unwrap();
        assert!(matches!(
            collinear.qr_decompose(),
            Err(LinalgError::RankDeficient { .. })
        ));

        let underdetermined = Matrix::new(2, 3, vec![1.0, 0.0, 1.0, 0.0, 1.0, 1.0]).unwrap();
        assert!(matches!(
            underdetermined.qr_decompose(),
            Err(LinalgError::Underdetermined { .. })
        ));
    }

    #[test]
    fn cancellable_factorization_and_solve_honor_pre_requested_cancellation() {
        let design = Matrix::new(3, 1, vec![1.0, 2.0, 3.0]).unwrap();
        let cancellation = AtomicBool::new(true);
        assert!(matches!(
            design.qr_decompose_cancellable(&cancellation),
            Err(LinalgError::Cancelled)
        ));
        assert!(matches!(
            design.solve_least_squares_cancellable(&[2.0, 4.0, 6.0], &cancellation),
            Err(LinalgError::Cancelled)
        ));
        assert!(matches!(
            design.solve_least_squares_with_standard_error_factors_cancellable(
                &[2.0, 4.0, 6.0],
                &cancellation,
            ),
            Err(LinalgError::Cancelled)
        ));
        let identity = Matrix::identity(1).unwrap();
        assert!(matches!(
            design.solve_least_squares_with_standard_error_factors_for_transform_cancellable(
                &[2.0, 4.0, 6.0],
                &identity,
                &cancellation,
            ),
            Err(LinalgError::Cancelled)
        ));
    }

    #[test]
    fn qr_observes_async_cancellation_within_one_second() {
        let matrix = Matrix::new(500_000, 1, vec![1.0; 500_000]).unwrap();
        let cancelled = Arc::new(AtomicBool::new(false));
        let worker_cancelled = Arc::clone(&cancelled);
        let barrier = Arc::new(Barrier::new(2));
        let worker_barrier = Arc::clone(&barrier);
        let worker = std::thread::spawn(move || {
            worker_barrier.wait();
            matrix.qr_decompose_cancellable(&worker_cancelled)
        });

        barrier.wait();
        std::thread::sleep(Duration::from_millis(5));
        let cancel_started = Instant::now();
        cancelled.store(true, Ordering::Release);
        assert!(matches!(
            worker.join().unwrap(),
            Err(LinalgError::Cancelled)
        ));
        assert!(cancel_started.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn rejects_non_finite_inputs_and_invalid_shapes() {
        let non_finite = Matrix::new(1, 1, vec![f64::NAN]).unwrap();
        assert!(matches!(
            non_finite.qr_decompose(),
            Err(LinalgError::NonFiniteInput { .. })
        ));

        assert!(matches!(
            Matrix::new(2, 2, vec![1.0]),
            Err(LinalgError::ShapeMismatch { .. })
        ));
    }

    proptest! {
        #![proptest_config(ProptestConfig {
            cases: 128,
            failure_persistence: None,
            rng_seed: proptest::test_runner::RngSeed::Fixed(20_261_216),
            ..ProptestConfig::default()
        })]

        #[test]
        fn qr_reconstructs_bounded_full_rank_matrices_and_keeps_q_orthonormal(
            values in prop::collection::vec(-10.0f64..10.0, 18)
        ) {
            let mut data = values;
            for diagonal in 0..3 {
                data[diagonal * 3 + diagonal] += 32.0;
            }
            let matrix = Matrix::new(6, 3, data).unwrap();
            let qr = matrix.qr_decompose().unwrap();
            let reconstructed = qr.q.multiply(&qr.r).unwrap();
            for (actual, expected) in reconstructed.as_slice().iter().zip(matrix.as_slice()) {
                prop_assert!(
                    (*actual - *expected).abs() <= 1.0e-10 * (1.0 + expected.abs()),
                    "QR reconstruction differs at {actual} versus {expected}"
                );
            }

            let gram = qr.q.transpose().unwrap().multiply(&qr.q).unwrap();
            for row in 0..gram.rows() {
                for col in 0..gram.cols() {
                    let expected = if row == col { 1.0 } else { 0.0 };
                    prop_assert!(
                        (gram.get(row, col).unwrap() - expected).abs() <= 1.0e-10,
                        "Q is not orthonormal at ({row}, {col})"
                    );
                }
            }
        }

        #[test]
        fn least_squares_solution_is_invariant_to_independent_column_units(
            values in prop::collection::vec(-2.0f64..2.0, 12),
            first_exponent in -9i32..=9i32,
            second_exponent in -9i32..=9i32
        ) {
            let mut base_data = values;
            base_data[0] += 4.0;
            base_data[3] += 4.0;
            let coefficients = [1.25, -0.75];
            let response = (0..6)
                .map(|row| {
                    base_data[row * 2] * coefficients[0]
                        + base_data[row * 2 + 1] * coefficients[1]
                })
                .collect::<Vec<_>>();
            let scales = [10.0_f64.powi(first_exponent), 10.0_f64.powi(second_exponent)];
            let scaled_data = base_data
                .iter()
                .enumerate()
                .map(|(index, value)| value * scales[index % 2])
                .collect();
            let design = Matrix::new(6, 2, scaled_data).unwrap();
            let actual = design.solve_least_squares(&response).unwrap();

            for column in 0..2 {
                let expected = coefficients[column] / scales[column];
                let relative_error = (actual[column] - expected).abs() / expected.abs();
                prop_assert!(
                    relative_error <= 1.0e-7,
                    "column {} at exponents ({}, {}): actual {}, expected {}, relative error {}",
                    column,
                    first_exponent,
                    second_exponent,
                    actual[column],
                    expected,
                    relative_error
                );
            }
        }
    }

    #[test]
    fn cholesky_factors_a_certified_two_by_two_matrix_and_solves_it() {
        // A = [[4, 2], [2, 3]] has the exact factor L = [[2, 0], [1, sqrt(2)]].
        let matrix = Matrix::new(2, 2, vec![4.0, 2.0, 2.0, 3.0]).unwrap();
        let cholesky = matrix.cholesky_decompose().unwrap();
        assert_close(cholesky.lower.get(0, 0).unwrap(), 2.0, 1e-15);
        assert_close(cholesky.lower.get(1, 0).unwrap(), 1.0, 1e-15);
        assert_close(cholesky.lower.get(0, 1).unwrap(), 0.0, 0.0);
        assert_close(cholesky.lower.get(1, 1).unwrap(), 2.0_f64.sqrt(), 1e-15);
        let solution = cholesky.solve(&[6.0, 5.0]).unwrap();
        assert_close(solution[0], 1.0, 1e-14);
        assert_close(solution[1], 1.0, 1e-14);
    }

    #[test]
    fn cholesky_reports_rectangular_asymmetric_and_indefinite_inputs() {
        let rectangular = Matrix::new(2, 3, vec![0.0_f64; 6]).unwrap();
        assert!(matches!(
            rectangular.cholesky_decompose(),
            Err(LinalgError::NotSquare { rows: 2, cols: 3 })
        ));
        let asymmetric = Matrix::new(2, 2, vec![4.0, 1.0, 2.0, 3.0]).unwrap();
        assert!(matches!(
            asymmetric.cholesky_decompose(),
            Err(LinalgError::NotSymmetric { row: 0, col: 1 })
        ));
        // [[1, 2], [2, 1]] is symmetric but the second pivot is 1 - 4 < 0.
        let indefinite = Matrix::new(2, 2, vec![1.0, 2.0, 2.0, 1.0]).unwrap();
        assert!(matches!(
            indefinite.cholesky_decompose(),
            Err(LinalgError::NotPositiveDefinite { pivot: 1 })
        ));
    }

    #[test]
    fn cholesky_reconstructs_a_dominant_four_by_four_matrix() {
        // 5I + J is symmetric positive definite; the factor is proven by
        // reconstruction and by solving a system with a known product.
        let order = 4;
        let mut data = vec![1.0_f64; order * order];
        for diagonal in 0..order {
            data[diagonal * order + diagonal] = 5.0;
        }
        let matrix = Matrix::new(order, order, data).unwrap();
        let cholesky = matrix.cholesky_decompose().unwrap();
        for row in 0..order {
            for col in 0..order {
                let mut reconstructed = 0.0_f64;
                for shared in 0..order {
                    reconstructed += cholesky.lower.get(row, shared).unwrap()
                        * cholesky.lower.get(col, shared).unwrap();
                }
                assert_close(reconstructed, matrix.get(row, col).unwrap(), 1e-13);
            }
        }
        let rhs = vec![1.0_f64, 2.0, 3.0, 4.0];
        let solution = cholesky.solve(&rhs).unwrap();
        for (row, expected) in rhs.iter().enumerate() {
            let mut product = 0.0_f64;
            for (col, coefficient) in solution.iter().enumerate() {
                product += matrix.get(row, col).unwrap() * coefficient;
            }
            assert_close(product, *expected, 1e-12);
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig {
            cases: 64,
            failure_persistence: None,
            rng_seed: proptest::test_runner::RngSeed::Fixed(20_261_219),
            ..ProptestConfig::default()
        })]

        #[test]
        fn cholesky_solves_dominant_random_gram_systems(
            entries in prop::collection::vec(-4.0f64..4.0, 9)
        ) {
            // Build a lower-triangular base L0 and use A = L0 L0ᵀ + I, which is
            // positive definite by construction, so the factorization must
            // never reject a generated case.
            let order = 3;
            let base = Matrix::new(order, order, entries).unwrap();
            let mut gram = vec![0.0_f64; order * order];
            for row in 0..order {
                for col in 0..order {
                    let mut sum = 0.0_f64;
                    for shared in 0..order {
                        if shared <= row.min(col) {
                            sum += base.get(row, shared).unwrap() * base.get(col, shared).unwrap();
                        }
                    }
                    gram[row * order + col] = sum;
                }
            }
            for diagonal in 0..order {
                gram[diagonal * order + diagonal] += 1.0;
            }
            let matrix = Matrix::new(order, order, gram).unwrap();
            let cholesky = matrix.cholesky_decompose().unwrap();
            let rhs = vec![1.0_f64, -2.0, 3.0];
            let solution = cholesky.solve(&rhs).unwrap();
            for (row, expected) in rhs.iter().enumerate() {
                let mut product = 0.0_f64;
                for (col, coefficient) in solution.iter().enumerate() {
                    product += matrix.get(row, col).unwrap() * coefficient;
                }
                prop_assert!(
                    (product - expected).abs() <= 1e-9 * (1.0 + expected.abs()),
                    "Cholesky solve differs at row {row}: {product} versus {expected}"
                );
            }
        }
    }

    fn assert_symmetric_eigen_residual(
        matrix: &Matrix,
        eigen: &EigenDecomposition,
        tolerance: f64,
    ) {
        let order = matrix.rows();
        for (index, value) in eigen.values.iter().enumerate() {
            for row in 0..order {
                let mut product = 0.0_f64;
                for col in 0..order {
                    let loading = eigen.vectors.get(col, index).unwrap();
                    product += matrix.get(row, col).unwrap() * loading;
                }
                let expected = value * eigen.vectors.get(row, index).unwrap();
                let difference = (product - expected).abs();
                assert!(
                    difference <= tolerance,
                    "eigen residual {difference} at ({row}, {index}) exceeds {tolerance}"
                );
            }
        }
        let gram = eigen
            .vectors
            .transpose()
            .unwrap()
            .multiply(&eigen.vectors)
            .unwrap();
        for row in 0..order {
            for col in 0..order {
                let expected = if row == col { 1.0 } else { 0.0 };
                assert_close(gram.get(row, col).unwrap(), expected, tolerance.max(1e-15));
            }
        }
    }

    #[test]
    fn eigen_symmetric_diagonalizes_a_two_by_two_matrix() {
        // [[2, 1], [1, 2]] has eigenvalues 3 and 1 with eigenvectors along
        // (1, 1) and (1, -1); the residual checks the sign-independent claim.
        let matrix = Matrix::new(2, 2, vec![2.0, 1.0, 1.0, 2.0]).unwrap();
        let eigen = matrix.eigen_symmetric().unwrap();
        assert_close(eigen.values[0], 3.0, 1e-14);
        assert_close(eigen.values[1], 1.0, 1e-14);
        assert_symmetric_eigen_residual(&matrix, &eigen, 1e-12);
    }

    #[test]
    fn eigen_symmetric_sorts_diagonal_entries_descending() {
        let values = vec![5.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 3.0];
        let matrix = Matrix::new(3, 3, values).unwrap();
        let eigen = matrix.eigen_symmetric().unwrap();
        assert_eq!(eigen.values.len(), 3);
        assert_close(eigen.values[0], 5.0, 0.0);
        assert_close(eigen.values[1], 3.0, 0.0);
        assert_close(eigen.values[2], 1.0, 0.0);
        assert_symmetric_eigen_residual(&matrix, &eigen, 0.0);
    }

    #[test]
    fn eigen_symmetric_keeps_residual_and_trace_on_a_gram_matrix() {
        // Gram of a fixed 4x3 design: symmetric positive semidefinite, so the
        // eigenvalues must stay non-negative and sum to the trace.
        let values = vec![1.0, 2.0, 0.5, 2.0, 3.0, 0.25, 0.5, 0.25, 1.5, 1.5, 1.0, 2.5];
        let design = Matrix::new(4, 3, values).unwrap();
        let gram = design.transpose().unwrap().multiply(&design).unwrap();
        let eigen = gram.eigen_symmetric().unwrap();
        assert_symmetric_eigen_residual(&gram, &eigen, 1e-10);
        let trace = gram.get(0, 0).unwrap() + gram.get(1, 1).unwrap() + gram.get(2, 2).unwrap();
        let total: f64 = eigen.values.iter().sum();
        assert_close(total, trace, 1e-10);
        assert!(
            eigen.values[2] >= -1e-12,
            "positive semidefinite Gram went negative"
        );
    }

    #[test]
    fn eigen_symmetric_rejects_rectangular_and_asymmetric_matrices() {
        let rectangular = Matrix::new(2, 3, vec![0.0_f64; 6]).unwrap();
        assert!(matches!(
            rectangular.eigen_symmetric(),
            Err(LinalgError::NotSquare { rows: 2, cols: 3 })
        ));
        let asymmetric = Matrix::new(2, 2, vec![4.0, 1.0, 2.0, 3.0]).unwrap();
        assert!(matches!(
            asymmetric.eigen_symmetric(),
            Err(LinalgError::NotSymmetric { row: 0, col: 1 })
        ));
    }

    proptest! {
        #![proptest_config(ProptestConfig {
            cases: 64,
            failure_persistence: None,
            rng_seed: proptest::test_runner::RngSeed::Fixed(20_261_220),
            ..ProptestConfig::default()
        })]

        #[test]
        fn eigen_symmetric_residuals_stay_small_for_random_symmetric_matrices(
            entries in prop::collection::vec(-5.0f64..5.0, 9)
        ) {
            // Symmetrize arbitrary draws so every generated case is admissible.
            let order = 3;
            let mut data = vec![0.0_f64; order * order];
            for row in 0..order {
                for col in 0..order {
                    let forward = entries[row * order + col];
                    let backward = entries[col * order + row];
                    data[row * order + col] = 0.5 * (forward + backward);
                }
            }
            let matrix = Matrix::new(order, order, data).unwrap();
            let eigen = matrix.eigen_symmetric().unwrap();
            let tolerance = 1e-10 * (1.0 + matrix.frobenius_norm());
            for (index, value) in eigen.values.iter().enumerate() {
                for row in 0..order {
                    let mut product = 0.0_f64;
                    for col in 0..order {
                        let loading = eigen.vectors.get(col, index).unwrap();
                        product += matrix.get(row, col).unwrap() * loading;
                    }
                    let expected = value * eigen.vectors.get(row, index).unwrap();
                    let difference = product - expected;
                    prop_assert!(
                        difference.abs() <= tolerance,
                        "eigen residual {difference} at ({row}, {index})"
                    );
                }
            }
        }
    }

    fn assert_orthonormal_columns(matrix: &Matrix, tolerance: f64) {
        let gram = matrix.transpose().unwrap().multiply(matrix).unwrap();
        for row in 0..gram.rows() {
            for col in 0..gram.cols() {
                let expected = if row == col { 1.0 } else { 0.0 };
                assert_close(gram.get(row, col).unwrap(), expected, tolerance);
            }
        }
    }

    fn assert_svd_reconstruction(matrix: &Matrix, svd: &SvdDecomposition, tolerance: f64) {
        let order = svd.singular_values.len();
        for row in 0..matrix.rows() {
            for col in 0..matrix.cols() {
                let mut sum = 0.0_f64;
                for index in 0..order {
                    sum += svd.left_vectors.get(row, index).unwrap()
                        * svd.singular_values[index]
                        * svd.right_vectors.get(col, index).unwrap();
                }
                let expected = matrix.get(row, col).unwrap();
                let difference = (sum - expected).abs();
                assert!(
                    difference <= tolerance,
                    "svd reconstruction differs by {difference} at ({row}, {col})"
                );
            }
        }
        assert_orthonormal_columns(&svd.left_vectors, tolerance);
        assert_orthonormal_columns(&svd.right_vectors, tolerance);
    }

    #[test]
    fn svd_recovers_singular_values_of_a_diagonal_matrix() {
        // Orthogonal columns need no rotation, so the factors stay exact.
        let matrix = Matrix::new(2, 2, vec![3.0, 0.0, 0.0, -2.0]).unwrap();
        let svd = matrix.svd().unwrap();
        assert_eq!(svd.singular_values.len(), 2);
        assert_close(svd.singular_values[0], 3.0, 0.0);
        assert_close(svd.singular_values[1], 2.0, 0.0);
        assert_eq!(svd.left_vectors.rows(), 2);
        assert_eq!(svd.left_vectors.cols(), 2);
        assert_eq!(svd.right_vectors.rows(), 2);
        assert_eq!(svd.right_vectors.cols(), 2);
        assert_svd_reconstruction(&matrix, &svd, 0.0);
    }

    #[test]
    fn svd_matches_the_closed_form_of_a_wide_matrix() {
        // The singular values of [[1, 2, 3], [4, 5, 6]] are the square roots of
        // the eigenvalues (91 ± √8065) / 2 of A Aᵀ.
        let matrix = Matrix::new(2, 3, vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]).unwrap();
        let svd = matrix.svd().unwrap();
        assert_eq!(svd.singular_values.len(), 2);
        assert_close(svd.singular_values[0], 9.508032000695724, 1.0e-12);
        assert_close(svd.singular_values[1], 0.7728696356734833, 1.0e-12);
        assert_eq!(svd.left_vectors.rows(), 2);
        assert_eq!(svd.left_vectors.cols(), 2);
        assert_eq!(svd.right_vectors.rows(), 3);
        assert_eq!(svd.right_vectors.cols(), 2);
        assert_svd_reconstruction(&matrix, &svd, 1.0e-12);
    }

    #[test]
    fn svd_squares_to_the_eigenvalues_of_the_gram_matrix() {
        let values = vec![1.0, 2.0, 0.5, 2.0, 3.0, 0.25, 0.5, 0.25, 1.5, 1.5, 1.0, 2.5];
        let design = Matrix::new(4, 3, values).unwrap();
        let gram = design.transpose().unwrap().multiply(&design).unwrap();
        let eigen = gram.eigen_symmetric().unwrap();
        let svd = design.svd().unwrap();
        assert_eq!(svd.singular_values.len(), 3);
        for (index, value) in eigen.values.iter().enumerate() {
            let expected = value.max(0.0).sqrt();
            assert_close(svd.singular_values[index], expected, 1.0e-10);
        }
        assert_svd_reconstruction(&design, &svd, 1.0e-12);
    }

    #[test]
    fn svd_marks_duplicated_columns_as_a_zero_singular_value() {
        // The two columns are identical, so one rotation annihilates the
        // second: rank one reported through an exactly zero singular value.
        let matrix = Matrix::new(3, 2, vec![1.0, 1.0, 2.0, 2.0, 3.0, 3.0]).unwrap();
        let svd = matrix.svd().unwrap();
        assert_close(svd.singular_values[0], 28.0_f64.sqrt(), 1.0e-13);
        assert_close(svd.singular_values[1], 0.0, 1.0e-15);
        assert_svd_reconstruction(&matrix, &svd, 1.0e-13);
    }

    #[test]
    fn svd_completes_an_orthonormal_basis_for_a_zero_matrix() {
        // Every singular value is zero, so the whole left basis must come from
        // the canonical completion while both factors stay orthonormal.
        let matrix = Matrix::zeros(3, 2).unwrap();
        let svd = matrix.svd().unwrap();
        assert_eq!(svd.singular_values, vec![0.0, 0.0]);
        assert_eq!(svd.left_vectors.rows(), 3);
        assert_eq!(svd.left_vectors.cols(), 2);
        assert_svd_reconstruction(&matrix, &svd, 0.0);
    }

    #[test]
    fn svd_of_a_matrix_without_columns_returns_empty_factors() {
        let matrix = Matrix::zeros(0, 3).unwrap();
        let svd = matrix.svd().unwrap();
        assert!(svd.singular_values.is_empty());
        assert_eq!(svd.left_vectors.rows(), 0);
        assert_eq!(svd.left_vectors.cols(), 0);
        assert_eq!(svd.right_vectors.rows(), 3);
        assert_eq!(svd.right_vectors.cols(), 0);
    }

    #[test]
    fn svd_rejects_non_finite_entries_and_reports_cancellation() {
        let matrix = Matrix::new(2, 2, vec![0.0, f64::NAN, 1.0, 0.0]).unwrap();
        assert!(matches!(
            matrix.svd(),
            Err(LinalgError::NonFiniteInput { row: 0, col: 1 })
        ));
        let finite = Matrix::new(2, 2, vec![2.0, 0.0, 0.0, 1.0]).unwrap();
        let flag = AtomicBool::new(true);
        assert!(matches!(
            finite.svd_cancellable(&flag),
            Err(LinalgError::Cancelled)
        ));
    }

    proptest! {
        #![proptest_config(ProptestConfig {
            cases: 48,
            failure_persistence: None,
            rng_seed: proptest::test_runner::RngSeed::Fixed(20_261_221),
            ..ProptestConfig::default()
        })]

        #[test]
        fn svd_reconstructs_random_matrices_with_orthonormal_vectors(
            rows in 1usize..5,
            cols in 1usize..5,
            entries in prop::collection::vec(-3.0f64..3.0, 16)
        ) {
            let mut data = vec![0.0_f64; rows * cols];
            for (index, value) in data.iter_mut().enumerate() {
                *value = entries[index];
            }
            let matrix = Matrix::new(rows, cols, data).unwrap();
            let svd = matrix.svd().unwrap();
            let order = rows.min(cols);
            prop_assert_eq!(svd.singular_values.len(), order);
            prop_assert_eq!(svd.left_vectors.rows(), rows);
            prop_assert_eq!(svd.left_vectors.cols(), order);
            prop_assert_eq!(svd.right_vectors.rows(), cols);
            prop_assert_eq!(svd.right_vectors.cols(), order);
            for index in 1..order {
                prop_assert!(
                    svd.singular_values[index - 1] >= svd.singular_values[index],
                    "singular values are not sorted at {index}"
                );
            }
            let tolerance = 1e-11 * (1.0 + matrix.frobenius_norm());
            for row in 0..rows {
                for col in 0..cols {
                    let mut sum = 0.0_f64;
                    for index in 0..order {
                        sum += svd.left_vectors.get(row, index).unwrap()
                            * svd.singular_values[index]
                            * svd.right_vectors.get(col, index).unwrap();
                    }
                    let expected = matrix.get(row, col).unwrap();
                    prop_assert!(
                        (sum - expected).abs() <= tolerance,
                        "svd reconstruction differs at ({row}, {col})"
                    );
                }
            }
            let left_gram = svd
                .left_vectors
                .transpose()
                .unwrap()
                .multiply(&svd.left_vectors)
                .unwrap();
            let right_gram = svd
                .right_vectors
                .transpose()
                .unwrap()
                .multiply(&svd.right_vectors)
                .unwrap();
            for row in 0..order {
                for col in 0..order {
                    let expected = if row == col { 1.0 } else { 0.0 };
                    prop_assert!(
                        (left_gram.get(row, col).unwrap() - expected).abs() <= 1e-12,
                        "left vectors are not orthonormal at ({row}, {col})"
                    );
                    prop_assert!(
                        (right_gram.get(row, col).unwrap() - expected).abs() <= 1e-12,
                        "right vectors are not orthonormal at ({row}, {col})"
                    );
                }
            }
        }
    }

    #[test]
    fn rank_collapses_exactly_collinear_columns() {
        // The second column is exactly twice the first, so one rotation
        // annihilates it and the spectrum reports a single direction.
        let values = vec![1.0, 2.0, 2.0, 4.0, 3.0, 6.0, 4.0, 8.0];
        let collinear = Matrix::new(4, 2, values).unwrap();
        let singular = collinear.svd().unwrap().singular_values;
        assert_close(singular[1], 0.0, 0.0);
        assert_eq!(collinear.rank().unwrap(), 1);
        assert_eq!(collinear.rank_with_tolerance(0.0).unwrap(), 1);
    }

    #[test]
    fn rank_reports_near_collinearity_only_above_the_threshold() {
        // The second column tilts away from the first by 1e-9, so both
        // directions exist at full resolution while a coarser threshold has to
        // report the design as deficient at that scale.
        let values = vec![1.0, 1.0 + 1.0e-9, 2.0, 2.0 - 1.0e-9, 3.0, 3.0 + 1.0e-9];
        let tilted = Matrix::new(3, 2, values).unwrap();
        assert_eq!(tilted.rank().unwrap(), 2);
        assert_eq!(tilted.rank_with_tolerance(0.0).unwrap(), 2);
        assert_eq!(tilted.rank_with_tolerance(1.0e-6).unwrap(), 1);
    }

    #[test]
    fn rank_ignores_zero_columns_and_empty_designs() {
        let values = vec![1.0, 0.0, 2.0, 1.0, 0.0, 3.0, 1.0, 0.0, 4.0, 1.0, 0.0, 5.0];
        let with_zero_column = Matrix::new(4, 3, values).unwrap();
        assert_eq!(with_zero_column.rank().unwrap(), 2);
        assert_eq!(Matrix::zeros(3, 4).unwrap().rank().unwrap(), 0);
        assert_eq!(Matrix::zeros(0, 2).unwrap().rank().unwrap(), 0);
        let single = Matrix::new(3, 1, vec![2.0, 4.0, 6.0]).unwrap();
        assert_eq!(single.rank().unwrap(), 1);
    }

    #[test]
    fn rank_falls_with_the_threshold_on_an_ill_conditioned_hilbert_design() {
        // The 8x8 Hilbert matrix is the classic ill-conditioned design: every
        // singular value is genuine, but the tail vanishes below any working
        // threshold, which is what a collinearity check has to report.
        let order = 8;
        let mut data = vec![0.0_f64; order * order];
        for row in 0..order {
            for col in 0..order {
                data[row * order + col] = 1.0 / (row + col + 1) as f64;
            }
        }
        let design = Matrix::new(order, order, data).unwrap();
        assert_eq!(design.rank().unwrap(), order);
        assert_eq!(design.rank_with_tolerance(1.0e-4).unwrap(), 4);
        assert_eq!(design.rank_with_tolerance(1.0e-7).unwrap(), 6);
    }

    #[test]
    fn rank_rejects_invalid_thresholds_and_honors_cancellation() {
        let design = Matrix::new(2, 2, vec![1.0, 0.0, 0.0, 2.0]).unwrap();
        for tolerance in [-1.0, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                design.rank_with_tolerance(tolerance),
                Err(LinalgError::InvalidTolerance)
            ));
        }
        let flag = AtomicBool::new(true);
        assert!(matches!(
            design.rank_cancellable(&flag),
            Err(LinalgError::Cancelled)
        ));
    }

    proptest! {
        #![proptest_config(ProptestConfig {
            cases: 40,
            failure_persistence: None,
            rng_seed: proptest::test_runner::RngSeed::Fixed(20_261_222),
            ..ProptestConfig::default()
        })]

        #[test]
        fn rank_of_a_rank_one_outer_product_stays_at_most_one(
            left in prop::collection::vec(-4.0f64..4.0, 4),
            right in prop::collection::vec(-4.0f64..4.0, 3)
        ) {
            // An outer product has rank one by construction, so only a zero
            // direction can lower it; the negligible second singular value is
            // the claim that matters.
            let mut data = vec![0.0_f64; 12];
            for row in 0..4 {
                for col in 0..3 {
                    data[row * 3 + col] = left[row] * right[col];
                }
            }
            let matrix = Matrix::new(4, 3, data).unwrap();
            prop_assert!(matrix.rank().unwrap() <= 1);
            let singular = matrix.svd().unwrap().singular_values;
            prop_assert!(
                singular[1] <= 1e-12 * (1.0 + singular[0]),
                "the second singular value is not negligible"
            );
        }
    }
}
