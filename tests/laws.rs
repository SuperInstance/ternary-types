//! Arithmetic checked against plain integers mod 3: every value, every pair,
//! every triple, plus property tests for vectors, matrices and packing.

use proptest::prelude::*;
use ternary_types::{
    trits_to_bytes, PackedTrits, Ternary, TernaryMatrix, TritIterator, TritVector,
};

const ALL: [Ternary; 3] = [Ternary::Negative, Ternary::Neutral, Ternary::Positive];

/// The balanced representative of `n` mod 3, the reference for every op.
fn m3(n: i64) -> Ternary {
    match n.rem_euclid(3) {
        0 => Ternary::Neutral,
        1 => Ternary::Positive,
        _ => Ternary::Negative,
    }
}

fn v(t: Ternary) -> i64 {
    i64::from(t.to_i8())
}

#[test]
fn unary_ops_on_every_value() {
    for a in ALL {
        assert_eq!(-a, m3(-v(a)));
        assert_eq!(-(-a), a);
        assert_eq!(a + Ternary::Neutral, a);
        assert_eq!(a * Ternary::Positive, a);
        assert_eq!(a * Ternary::Neutral, Ternary::Neutral);
        assert_eq!(a + (-a), Ternary::Neutral);
        assert_eq!(a + a + a, Ternary::Neutral);
        assert_eq!(Ternary::from_i8(a.to_i8()), a);
        if a != Ternary::Neutral {
            assert_eq!(a * a, Ternary::Positive);
        }
    }
}

#[test]
fn binary_ops_on_every_pair() {
    for a in ALL {
        for b in ALL {
            assert_eq!(a + b, m3(v(a) + v(b)), "{a} + {b}");
            assert_eq!(a - b, m3(v(a) - v(b)), "{a} - {b}");
            assert_eq!(a * b, m3(v(a) * v(b)), "{a} * {b}");
            assert_eq!(a + b, b + a);
            assert_eq!(a * b, b * a);
            assert_eq!(a.cmp(&b), v(a).cmp(&v(b)));
        }
    }
}

#[test]
fn ring_laws_on_every_triple() {
    for a in ALL {
        for b in ALL {
            for c in ALL {
                assert_eq!((a + b) + c, a + (b + c));
                assert_eq!((a * b) * c, a * (b * c));
                assert_eq!(a * (b + c), a * b + a * c);
            }
        }
    }
}

#[test]
fn every_byte_converts_as_documented() {
    for b in i8::MIN..=i8::MAX {
        assert_eq!(Ternary::try_from(b).is_ok(), (-1..=1).contains(&b));
    }
    for b in u8::MIN..=u8::MAX {
        let expected = match b {
            0..=84 => Ternary::Negative,
            85..=170 => Ternary::Neutral,
            _ => Ternary::Positive,
        };
        assert_eq!(TritIterator::new(&[b]).next(), Some(expected));
    }
}

fn trit() -> impl Strategy<Value = Ternary> {
    prop::sample::select(ALL.to_vec())
}

fn pair(max: usize) -> impl Strategy<Value = (Vec<Ternary>, Vec<Ternary>)> {
    (0..max).prop_flat_map(|n| {
        (
            prop::collection::vec(trit(), n),
            prop::collection::vec(trit(), n),
        )
    })
}

/// Three matrices shaped `a x b`, `b x c` and `c x d`.
fn chain() -> impl Strategy<Value = (TernaryMatrix, TernaryMatrix, TernaryMatrix)> {
    (0usize..5, 0usize..5, 0usize..5, 0usize..5).prop_flat_map(|(a, b, c, d)| {
        let m = |r: usize, c: usize| {
            prop::collection::vec(trit(), r * c)
                .prop_map(move |x| TernaryMatrix::from_slice(r, c, &x))
        };
        (m(a, b), m(b, c), m(c, d))
    })
}

proptest! {
    #[test]
    fn vector_ops_match_integers((a, b) in pair(100)) {
        let (x, y) = (TritVector::new(&a), TritVector::new(&b));
        let dot: i64 = a.iter().zip(&b).map(|(&p, &q)| v(p) * v(q)).sum();
        prop_assert_eq!(x.dot(&y), m3(dot));
        for i in 0..a.len() {
            prop_assert_eq!(x.add(&y).get(i), Some(m3(v(a[i]) + v(b[i]))));
            prop_assert_eq!(x.mul(&y).get(i), Some(m3(v(a[i]) * v(b[i]))));
            prop_assert_eq!(x.negate().get(i), Some(m3(-v(a[i]))));
        }
        prop_assert_eq!(x.hamming_distance(&y), x.add(&y.negate()).count_nonzero());
    }

    #[test]
    fn packing_round_trips(a in prop::collection::vec(trit(), 0..=32)) {
        let p = PackedTrits::pack(&a).unwrap();
        prop_assert_eq!(p.len(), a.len());
        prop_assert_eq!(p.unpack(), a.clone());
        prop_assert_eq!(PackedTrits::new(p.bits(), a.len() as u8), p);
    }

    #[test]
    fn packed_new_is_always_canonical(bits: u64, count: u8) {
        let p = PackedTrits::new(bits, count);
        prop_assert!(p.len() <= 32);
        prop_assert_eq!(PackedTrits::pack(&p.unpack()), Some(p));
    }

    #[test]
    fn bytes_round_trip(a in prop::collection::vec(trit(), 0..100)) {
        let back: Vec<Ternary> = TritIterator::new(&trits_to_bytes(a.clone())).collect();
        prop_assert_eq!(back, a);
    }

    #[test]
    fn matrix_laws((a, b, c) in chain()) {
        prop_assert_eq!(a.matmul(&b).matmul(&c), a.matmul(&b.matmul(&c)));
        prop_assert_eq!(a.matmul(&b).transpose(), b.transpose().matmul(&a.transpose()));
        prop_assert_eq!(a.transpose().transpose(), a.clone());
        for i in 0..a.rows() {
            for j in 0..b.cols() {
                let sum: i64 = (0..a.cols())
                    .map(|k| v(a.get(i, k).unwrap()) * v(b.get(k, j).unwrap()))
                    .sum();
                prop_assert_eq!(a.matmul(&b).get(i, j), Some(m3(sum)));
            }
        }
    }
}
