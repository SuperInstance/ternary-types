//! A 2D matrix of trits with basic operations.

use alloc::vec;
use alloc::vec::Vec;

use crate::Ternary;
use crate::Ternary::Neutral;
use crate::TritVector;

/// A 2D matrix of trits stored in row-major order.
///
/// Products are computed **mod 3**.
///
/// ```
/// use ternary_types::trits::{N, P, Z};
/// use ternary_types::{TernaryMatrix, TritVector};
///
/// let m = TernaryMatrix::from_slice(2, 2, &[P, N, Z, P]);
/// let v = TritVector::new(&[P, P]);
/// assert_eq!(m.matvec(&v).as_slice(), &[Z, P]);
/// assert_eq!(m.transpose().as_slice(), &[P, Z, N, P]);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TernaryMatrix {
    rows: usize,
    cols: usize,
    data: Vec<Ternary>,
}

impl TernaryMatrix {
    /// `rows * cols`, panicking on overflow.
    fn cells(rows: usize, cols: usize) -> usize {
        rows.checked_mul(cols)
            .expect("matrix dimensions overflow usize")
    }

    /// Create a new matrix filled with `Neutral`.
    ///
    /// # Panics
    ///
    /// Panics if `rows * cols` overflows `usize` or cannot be allocated.
    pub fn new(rows: usize, cols: usize) -> Self {
        Self {
            rows,
            cols,
            data: vec![Neutral; Self::cells(rows, cols)],
        }
    }

    /// Create a matrix from a flat slice (row-major).
    ///
    /// # Panics
    ///
    /// Panics if `data.len() != rows * cols`, or if that product overflows.
    pub fn from_slice(rows: usize, cols: usize, data: &[Ternary]) -> Self {
        assert_eq!(
            data.len(),
            Self::cells(rows, cols),
            "data length must match rows * cols"
        );
        Self {
            rows,
            cols,
            data: data.to_vec(),
        }
    }

    /// Number of rows.
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// Number of columns.
    pub fn cols(&self) -> usize {
        self.cols
    }

    /// Get the trit at position `(r, c)`.
    pub fn get(&self, r: usize, c: usize) -> Option<Ternary> {
        if r >= self.rows || c >= self.cols {
            return None;
        }
        self.data.get(r * self.cols + c).copied()
    }

    /// Set the trit at position `(r, c)`. Returns `false`, changing nothing,
    /// if the position is out of bounds.
    pub fn set(&mut self, r: usize, c: usize, t: Ternary) -> bool {
        let inside = r < self.rows && c < self.cols;
        if inside {
            self.data[r * self.cols + c] = t;
        }
        inside
    }

    /// Get a row as a `TritVector`.
    pub fn row(&self, r: usize) -> Option<TritVector> {
        if r >= self.rows {
            return None;
        }
        let start = r * self.cols;
        Some(TritVector::new(&self.data[start..start + self.cols]))
    }

    /// Get a column as a `TritVector`.
    pub fn col(&self, c: usize) -> Option<TritVector> {
        if c >= self.cols {
            return None;
        }
        let mut col_data = Vec::with_capacity(self.rows);
        for r in 0..self.rows {
            col_data.push(self.data[r * self.cols + c]);
        }
        Some(TritVector::new(&col_data))
    }

    /// Matrix-matrix multiplication (mod 3).
    ///
    /// `C[i][j] = dot(A.row(i), B.col(j))`
    ///
    /// # Panics
    ///
    /// Panics if `self.cols() != other.rows()`.
    pub fn matmul(&self, other: &TernaryMatrix) -> Self {
        assert_eq!(self.cols, other.rows, "incompatible matrix dimensions");
        // Checked here, so that the product below cannot wrap.
        Self::cells(self.rows, other.cols);
        Self {
            rows: self.rows,
            cols: other.cols,
            data: crate::planes::matmul(&self.data, &other.data, self.rows, self.cols, other.cols),
        }
    }

    /// Matrix-vector multiplication (mod 3).
    ///
    /// # Panics
    ///
    /// Panics if `self.cols() != vec.len()`.
    pub fn matvec(&self, vec: &TritVector) -> TritVector {
        assert_eq!(self.cols, vec.len(), "incompatible dimensions");
        let dots = (0..self.rows).map(|r| {
            let row = &self.data[r * self.cols..(r + 1) * self.cols];
            crate::planes::dot(row, vec.as_slice())
        });
        TritVector::from(dots.collect::<Vec<_>>())
    }

    /// Transpose the matrix.
    pub fn transpose(&self) -> Self {
        let mut result = TernaryMatrix::new(self.cols, self.rows);
        for r in 0..self.rows {
            for c in 0..self.cols {
                if let Some(t) = self.get(r, c) {
                    result.set(c, r, t);
                }
            }
        }
        result
    }

    /// The underlying trits in row-major order.
    pub fn as_slice(&self) -> &[Ternary] {
        &self.data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Ternary::{Negative, Positive};

    #[test]
    fn identity_matmul() {
        // 2x2 identity: [[+1, 0], [0, +1]]
        let mut eye = TernaryMatrix::new(2, 2);
        eye.set(0, 0, Positive);
        eye.set(1, 1, Positive);

        let mut a = TernaryMatrix::new(2, 2);
        a.set(0, 0, Positive);
        a.set(0, 1, Negative);
        a.set(1, 0, Neutral);
        a.set(1, 1, Positive);

        let b = a.matmul(&eye);
        assert_eq!(a, b);
    }

    #[test]
    fn transpose_symmetry() {
        let mut m = TernaryMatrix::new(2, 3);
        m.set(0, 0, Positive);
        m.set(0, 1, Negative);
        m.set(1, 2, Positive);

        let t = m.transpose();
        assert_eq!(t.rows(), 3);
        assert_eq!(t.cols(), 2);
        assert_eq!(t.get(0, 0), Some(Positive));
        assert_eq!(t.get(1, 0), Some(Negative));
        assert_eq!(t.get(2, 1), Some(Positive));
    }

    #[test]
    fn matvec_product() {
        let mut m = TernaryMatrix::new(2, 3);
        m.set(0, 0, Positive);
        m.set(0, 1, Negative);
        m.set(0, 2, Neutral);
        m.set(1, 0, Neutral);
        m.set(1, 1, Positive);
        m.set(1, 2, Negative);

        let v = TritVector::new(&[Positive, Neutral, Positive]);
        let result = m.matvec(&v);
        // row0: +1*+1 + -1*0 + 0*+1 = +1
        // row1: 0*+1 + +1*0 + -1*+1 = -1
        assert_eq!(result.as_slice(), &[Positive, Negative]);
    }
}
