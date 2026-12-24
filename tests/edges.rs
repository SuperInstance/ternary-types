//! Out-of-range and mismatched input.

use std::panic::catch_unwind;
use ternary_types::{PackedTrits, Ternary, TernaryError, TernaryMatrix, TritVector};

#[test]
fn bad_integers_are_errors_not_panics() {
    assert_eq!(
        TritVector::try_from(vec![1i8, 2, 3]),
        Err(TernaryError::InvalidValue(2))
    );
    assert_eq!(
        Ternary::try_from(i64::MIN),
        Err(TernaryError::InvalidValue(i64::MIN))
    );
}

#[test]
fn mismatched_lengths_panic() {
    let (a, b) = (TritVector::zeros(2), TritVector::zeros(3));
    assert!(catch_unwind(|| a.dot(&b)).is_err());
    assert!(catch_unwind(|| a.add(&b)).is_err());
    assert!(catch_unwind(|| a.mul(&b)).is_err());
    assert!(catch_unwind(|| a.hamming_distance(&b)).is_err());
}

#[test]
fn out_of_range_writes_are_reported() {
    let p = Ternary::Positive;
    let mut vector = TritVector::zeros(1);
    assert!(vector.set(0, p));
    assert!(!vector.set(1, p));
    let mut matrix = TernaryMatrix::new(1, 1);
    assert!(matrix.set(0, 0, p));
    assert!(!matrix.set(0, 1, p));
    let mut packed = PackedTrits::new(0, 1);
    assert!(packed.set(0, p));
    assert!(!packed.set(1, p));
    assert_eq!(packed.bits(), 0b01);
}

#[test]
fn oversized_input_is_not_truncated() {
    assert!(TritVector::zeros(32).pack().is_some());
    assert!(TritVector::zeros(33).pack().is_none());
}

#[test]
fn overflowing_dimensions_panic() {
    assert!(catch_unwind(|| TernaryMatrix::new(usize::MAX, 2)).is_err());
}

#[test]
fn one_byte_per_trit() {
    assert_eq!(std::mem::size_of::<Ternary>(), 1);
}
