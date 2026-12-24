//! A heap-allocated vector of trits with arithmetic operations.

use alloc::vec;
use alloc::vec::Vec;

use crate::Ternary::{Neutral, Positive};
use crate::{Ternary, TernaryError};

/// A heap-allocated vector of trits.
///
/// Provides arithmetic operations, dot products, and conversions. Each trit is
/// stored as one byte; see [`PackedTrits`](crate::PackedTrits) for 2 bits per
/// trit.
///
/// Operations on two vectors require equal lengths and panic otherwise.
///
/// ```
/// use ternary_types::trits::{N, P, Z};
/// use ternary_types::TritVector;
///
/// let a = TritVector::new(&[P, N, Z]);
/// let b = TritVector::new(&[P, P, N]);
/// assert_eq!(a.dot(&b), Z); // (+1) + (-1) + 0
/// assert_eq!(a.add(&b).as_slice(), &[N, Z, N]); // +1 + +1 = -1 (mod 3)
/// assert_eq!(a.hamming_distance(&b), 2);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TritVector {
    data: Vec<Ternary>,
}

impl TritVector {
    /// Create a new `TritVector` from a slice of `Ternary` values.
    pub fn new(trits: &[Ternary]) -> Self {
        Self {
            data: trits.to_vec(),
        }
    }

    /// Create a `TritVector` of length `n` filled with `Neutral`.
    pub fn zeros(len: usize) -> Self {
        Self {
            data: vec![Neutral; len],
        }
    }

    /// Create a `TritVector` of length `n` filled with `Positive`.
    pub fn ones(len: usize) -> Self {
        Self {
            data: vec![Positive; len],
        }
    }

    /// The length of this vector.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Is this vector empty?
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Get the trit at index `i`.
    pub fn get(&self, i: usize) -> Option<Ternary> {
        self.data.get(i).copied()
    }

    /// Set the trit at index `i`. Returns `false`, changing nothing, if `i`
    /// is out of bounds.
    pub fn set(&mut self, i: usize, t: Ternary) -> bool {
        match self.data.get_mut(i) {
            Some(e) => {
                *e = t;
                true
            }
            None => false,
        }
    }

    /// Panic unless `other` has the same length as `self`.
    fn check_len(&self, other: &TritVector) {
        assert_eq!(self.len(), other.len(), "TritVector lengths differ");
    }

    /// Return a reference to the underlying slice.
    pub fn as_slice(&self) -> &[Ternary] {
        &self.data
    }

    /// Convert to a `Vec<i8>`.
    pub fn to_i8_vec(&self) -> Vec<i8> {
        self.data.iter().map(|&t| i8::from(t)).collect()
    }

    /// Convert to a `Vec<f64>`.
    pub fn to_f64_vec(&self) -> Vec<f64> {
        self.data.iter().map(|&t| i8::from(t) as f64).collect()
    }

    /// Dot product of two `TritVector`s.
    ///
    /// Returns a `Ternary`: the sum of the element-wise products **mod 3**.
    ///
    /// # Panics
    ///
    /// Panics if the lengths differ.
    pub fn dot(&self, other: &TritVector) -> Ternary {
        self.check_len(other);
        let mut sum = Neutral;
        for (a, b) in self.data.iter().zip(other.data.iter()) {
            sum = sum + (*a * *b);
        }
        sum
    }

    /// Element-wise addition.
    ///
    /// # Panics
    ///
    /// Panics if the lengths differ.
    pub fn add(&self, other: &TritVector) -> Self {
        self.check_len(other);
        let data: Vec<Ternary> = self
            .data
            .iter()
            .zip(other.data.iter())
            .map(|(&a, &b)| a + b)
            .collect();
        Self { data }
    }

    /// Element-wise multiplication.
    ///
    /// # Panics
    ///
    /// Panics if the lengths differ.
    pub fn mul(&self, other: &TritVector) -> Self {
        self.check_len(other);
        let data: Vec<Ternary> = self
            .data
            .iter()
            .zip(other.data.iter())
            .map(|(&a, &b)| a * b)
            .collect();
        Self { data }
    }

    /// Negate all elements.
    pub fn negate(&self) -> Self {
        let data: Vec<Ternary> = self.data.iter().map(|&t| -t).collect();
        Self { data }
    }

    /// Popcount of non-zero trits (L0 "norm").
    pub fn count_nonzero(&self) -> usize {
        self.data.iter().filter(|t| t.is_nonzero()).count()
    }

    /// Hamming distance: number of positions where trits differ.
    ///
    /// # Panics
    ///
    /// Panics if the lengths differ.
    pub fn hamming_distance(&self, other: &TritVector) -> usize {
        self.check_len(other);
        self.data
            .iter()
            .zip(other.data.iter())
            .filter(|(a, b)| a != b)
            .count()
    }

    /// Pack this vector into a [`PackedTrits`](crate::PackedTrits), or `None`
    /// if it holds more than [`TRITS_PER_U64`](crate::TRITS_PER_U64) trits.
    pub fn pack(&self) -> Option<crate::PackedTrits> {
        crate::PackedTrits::pack(&self.data)
    }
}

impl From<Vec<Ternary>> for TritVector {
    fn from(v: Vec<Ternary>) -> Self {
        Self { data: v }
    }
}

impl From<TritVector> for Vec<Ternary> {
    fn from(v: TritVector) -> Self {
        v.data
    }
}

/// Fails on the first value that is not `-1`, `0`, or `1`.
impl TryFrom<Vec<i8>> for TritVector {
    type Error = TernaryError;

    fn try_from(v: Vec<i8>) -> Result<Self, Self::Error> {
        let data = v
            .into_iter()
            .map(Ternary::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self { data })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Ternary::Negative;

    #[test]
    fn dot_product() {
        let a = TritVector::new(&[Positive, Negative, Neutral]);
        let b = TritVector::new(&[Positive, Positive, Negative]);
        // dot = (+1*+1) + (-1*+1) + (0*-1) = +1 + -1 + 0 = 0 (Neutral)
        assert_eq!(a.dot(&b), Neutral);
    }

    #[test]
    fn add_vectors() {
        let a = TritVector::new(&[Positive, Negative, Positive]);
        let b = TritVector::new(&[Negative, Positive, Positive]);
        let c = a.add(&b);
        // +1 + -1 = 0, -1 + +1 = 0, +1 + +1 = -1
        assert_eq!(c.as_slice(), &[Neutral, Neutral, Negative]);
    }

    #[test]
    fn hamming_distance() {
        let a = TritVector::new(&[Positive, Negative, Neutral]);
        let b = TritVector::new(&[Positive, Neutral, Neutral]);
        assert_eq!(a.hamming_distance(&b), 1);
    }

    #[test]
    fn count_nonzero() {
        let v = TritVector::new(&[Positive, Neutral, Negative, Neutral, Positive]);
        assert_eq!(v.count_nonzero(), 3);
    }

    #[test]
    fn from_i8_vec() {
        let v = TritVector::try_from(vec![1i8, 0, -1, 1]).unwrap();
        assert_eq!(v.as_slice(), &[Positive, Neutral, Negative, Positive]);
    }

    #[test]
    fn pack_unpack() {
        let v = TritVector::new(&[Negative, Positive, Negative, Neutral]);
        let packed = v.pack().unwrap();
        let unpacked = packed.unpack();
        assert_eq!(unpacked, v.as_slice());
    }
}
