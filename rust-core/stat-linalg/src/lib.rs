//! Safe, dependency-free linear algebra foundations for the StatForge engine.
//!
//! The first implementation focuses on rectangular Householder QR and
//! least-squares solving. It deliberately returns an explicit rank error for
//! singular or underdetermined designs instead of silently producing unstable
//! coefficients.

use std::error::Error;
use std::fmt::{self, Display, Formatter};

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
            Self::VectorLengthMismatch { expected, actual } => write!(
                f,
                "vector length must be {expected} but received {actual}"
            ),
            Self::IndexOutOfBounds {
                row,
                col,
                rows,
                cols,
            } => write!(
                f,
                "matrix index ({row}, {col}) is outside {rows}x{cols} bounds"
            ),
            Self::Underdetermined { rows, cols } => write!(
                f,
                "least-squares system has {rows} rows but {cols} columns"
            ),
            Self::RankDeficient {
                column,
                estimated_rank,
            } => write!(
                f,
                "matrix is rank deficient at column {column}; estimated rank is {estimated_rank}"
            ),
            Self::NonFiniteInput { row, col } => {
                write!(f, "matrix input at ({row}, {col}) is not finite")
            }
            Self::NonFiniteIntermediate { row, col } => {
                write!(f, "non-finite numerical result at ({row}, {col})")
            }
            Self::SizeOverflow => f.write_str("matrix dimensions overflow addressable size"),
            Self::AllocationFailed => f.write_str("unable to allocate matrix storage"),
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
        self.validate_finite()?;
        rhs.validate_finite()?;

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
        let rows = self.rows;
        let cols = self.cols;
        if rows < cols {
            return Err(LinalgError::Underdetermined { rows, cols });
        }
        self.validate_finite()?;

        let mut r_work = Self::zeros(rows, cols)?;
        let mut column_scales = zero_vector(cols)?;
        for col in 0..cols {
            let mut column_scale = 0.0_f64;
            for row in 0..rows {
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
                let index = row * cols + col;
                r_work.data[index] = self.data[index] / column_scale;
            }
        }

        let scale = r_work.frobenius_norm();
        if !scale.is_finite() {
            return Err(LinalgError::NonFiniteIntermediate { row: 0, col: 0 });
        }
        let tolerance = f64::EPSILON * rows.max(cols) as f64 * scale;
        let mut reflector_head = zero_vector(cols)?;
        let mut reflector_beta = zero_vector(cols)?;

        for column in 0..cols {
            let mut column_norm = 0.0_f64;
            for row in column..rows {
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
                let mut dot = head * r_work.data[column * cols + target_col];
                for row in column + 1..rows {
                    dot += r_work.data[row * cols + column]
                        * r_work.data[row * cols + target_col];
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
        let mut q = Self::zeros(rows, cols)?;
        for i in 0..cols {
            q.data[i * cols + i] = 1.0;
        }
        for column in (0..cols).rev() {
            let head = reflector_head[column];
            let beta = reflector_beta[column];
            for target_col in 0..cols {
                let mut dot = head * q.data[column * cols + target_col];
                for row in column + 1..rows {
                    dot += r_work.data[row * cols + column]
                        * q.data[row * cols + target_col];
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

        let mut r = Self::zeros(cols, cols)?;
        for row in 0..cols {
            for col in row..cols {
                let value = r_work.data[row * cols + col] * column_scales[col];
                if !value.is_finite() {
                    return Err(LinalgError::NonFiniteIntermediate { row, col });
                }
                r.data[row * cols + col] = value;
            }
        }
        Ok(QrDecomposition { q, r })
    }

    /// Solves the full-column-rank least-squares problem `min ||Ax - b||₂`
    /// using thin Householder QR and backward substitution.
    pub fn solve_least_squares(&self, rhs: &[f64]) -> Result<Vec<f64>, LinalgError> {
        if rhs.len() != self.rows {
            return Err(LinalgError::VectorLengthMismatch {
                expected: self.rows,
                actual: rhs.len(),
            });
        }
        for (row, value) in rhs.iter().enumerate() {
            if !value.is_finite() {
                return Err(LinalgError::NonFiniteInput { row, col: 0 });
            }
        }

        let qr = self.qr_decompose()?;
        let mut projected = zero_vector(self.cols)?;
        for (col, projected_value) in projected.iter_mut().enumerate() {
            let mut value = 0.0;
            for (row, rhs_value) in rhs.iter().enumerate() {
                value += qr.q.data[row * self.cols + col] * rhs_value;
            }
            if !value.is_finite() {
                return Err(LinalgError::NonFiniteIntermediate { row: 0, col });
            }
            *projected_value = value;
        }

        let mut solution = zero_vector(self.cols)?;
        for row in (0..self.cols).rev() {
            let mut value = projected[row];
            for col in row + 1..self.cols {
                value -= qr.r.data[row * self.cols + col] * solution[col];
            }
            let diagonal = qr.r.data[row * self.cols + row];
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
        Ok(solution)
    }

    fn validate_finite(&self) -> Result<(), LinalgError> {
        for (index, value) in self.data.iter().enumerate() {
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

/// Thin QR factors. `q` is `m x n`; `r` is `n x n`.
#[derive(Debug, Clone, PartialEq)]
pub struct QrDecomposition {
    pub q: Matrix,
    pub r: Matrix,
}

fn zero_vector(length: usize) -> Result<Vec<f64>, LinalgError> {
    let mut values = Vec::new();
    values
        .try_reserve_exact(length)
        .map_err(|_| LinalgError::AllocationFailed)?;
    values.resize(length, 0.0);
    Ok(values)
}

#[cfg(test)]
mod tests {
    use super::{LinalgError, Matrix};

    fn assert_close(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "actual {actual}, expected {expected}, tolerance {tolerance}"
        );
    }

    #[test]
    fn thin_qr_reconstructs_input_and_q_is_orthonormal() {
        let matrix = Matrix::new(
            4,
            2,
            vec![1.0, 2.0, 2.0, -1.0, 3.0, 0.5, 4.0, 3.0],
        )
        .unwrap();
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
        let design = Matrix::new(
            4,
            2,
            vec![1.0, 1.0, 1.0, 2.0, 1.0, 3.0, 1.0, 4.0],
        )
        .unwrap();
        let coefficients = design
            .solve_least_squares(&[6.0, 6.5, 7.0, 7.5])
            .unwrap();
        assert_close(coefficients[0], 5.5, 1.0e-12);
        assert_close(coefficients[1], 0.5, 1.0e-12);
    }

    #[test]
    fn solves_predictors_with_very_different_units() {
        let design = Matrix::new(
            4,
            2,
            vec![
                1.0e9, 1.0e-9, 1.0e9, 2.0e-9, 1.0e9, 3.0e-9, 1.0e9, 4.0e-9,
            ],
        )
        .unwrap();
        let coefficients = design
            .solve_least_squares(&[2.0, 3.0, 4.0, 5.0])
            .unwrap();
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
}
