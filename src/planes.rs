//! Trits as two bit planes, for doing sixty-four at once.
//!
//! One word holds the `+1`s of 64 trits and another the `-1`s. Addition mod 3
//! is then seven logic operations, however many of the 64 are nonzero. On top
//! of that, products of larger matrices look four rows up in a table instead
//! of adding them one by one. The two ideas together are described in Boothby
//! and Bradshaw, "Bitslicing and the Method of Four Russians Over Larger
//! Finite Fields" (2009), <https://arxiv.org/abs/0901.1413>.

use alloc::vec;
use alloc::vec::Vec;

use crate::Ternary::{self, Negative, Neutral, Positive};

/// Sixty-four trits: the `+1`s and the `-1`s.
#[derive(Clone, Copy, Default)]
struct Word {
    pos: u64,
    neg: u64,
}

const ZERO: Word = Word { pos: 0, neg: 0 };

impl Word {
    #[inline]
    fn plus(self, rhs: Self) -> Self {
        let t = (self.pos | rhs.neg) ^ (self.neg | rhs.pos);
        Self {
            pos: (self.neg | rhs.neg) ^ t,
            neg: (self.pos | rhs.pos) ^ t,
        }
    }

    #[inline]
    fn negated(self) -> Self {
        Self {
            pos: self.neg,
            neg: self.pos,
        }
    }
}

/// `row += sign * other`, for a nonzero sign.
#[inline]
fn add_row(row: &mut [Word], other: &[Word], sign: Ternary) {
    if sign == Negative {
        for (a, b) in row.iter_mut().zip(other) {
            *a = a.plus(b.negated());
        }
    } else {
        for (a, b) in row.iter_mut().zip(other) {
            *a = a.plus(*b);
        }
    }
}

/// How many rows share one table, and how many sums of them there are.
const GROUP: usize = 4;
const SUMS: usize = 81;

/// Below this many rows on the left, a table costs more than it saves.
const TABLE_FROM: usize = 32;

/// The product mod 3 of a `rows * inner` and an `inner * cols` matrix, both
/// row-major.
pub(crate) fn matmul(
    a: &[Ternary],
    b: &[Ternary],
    rows: usize,
    inner: usize,
    cols: usize,
) -> Vec<Ternary> {
    if rows == 0 || inner == 0 || cols == 0 {
        return vec![Neutral; rows * cols];
    }
    let width = cols.div_ceil(64);
    let mut packed = vec![ZERO; inner * width];
    for (row, trits) in packed.chunks_exact_mut(width).zip(b.chunks_exact(cols)) {
        for (word, trits) in row.iter_mut().zip(trits.chunks(64)) {
            for (i, &t) in trits.iter().enumerate() {
                word.pos |= u64::from(t == Positive) << i;
                word.neg |= u64::from(t == Negative) << i;
            }
        }
    }

    let mut out = vec![ZERO; rows * width];
    if rows < TABLE_FROM {
        for (row, signs) in out.chunks_exact_mut(width).zip(a.chunks_exact(inner)) {
            for (other, &sign) in packed.chunks_exact(width).zip(signs) {
                if sign != Neutral {
                    add_row(row, other, sign);
                }
            }
        }
    } else {
        let mut table = vec![ZERO; SUMS * width];
        for (g, group) in packed.chunks(GROUP * width).enumerate() {
            // Entry d0 + 3*d1 + 9*d2 + 27*d3 is the sum of row i taken di
            // times, and -1 is written 2. Entry 0 is never written, so it
            // stays zero; every other entry is made from a smaller one.
            let mut filled = 1;
            for other in group.chunks_exact(width) {
                for (digit, sign) in [(1, Positive), (2, Negative)] {
                    for from in 0..filled {
                        let to = (from + digit * filled) * width;
                        table.copy_within(from * width..(from + 1) * width, to);
                        add_row(&mut table[to..to + width], other, sign);
                    }
                }
                filled *= 3;
            }
            for (row, signs) in out.chunks_exact_mut(width).zip(a.chunks_exact(inner)) {
                let signs = &signs[g * GROUP..inner.min((g + 1) * GROUP)];
                let entry = signs.iter().rev().fold(0, |entry, &sign| {
                    entry * 3
                        + match sign {
                            Neutral => 0,
                            Positive => 1,
                            Negative => 2,
                        }
                });
                if entry != 0 {
                    add_row(row, &table[entry * width..(entry + 1) * width], Positive);
                }
            }
        }
    }

    let mut trits = Vec::with_capacity(rows * cols);
    for row in out.chunks_exact(width) {
        trits.extend((0..cols).map(|c| {
            let word = row[c / 64];
            if word.pos >> (c % 64) & 1 == 1 {
                Positive
            } else if word.neg >> (c % 64) & 1 == 1 {
                Negative
            } else {
                Neutral
            }
        }));
    }
    trits
}

/// The dot product mod 3. The sum is an ordinary one, brought back mod 3 at
/// the end, which a compiler can do many trits at a time.
pub(crate) fn dot(a: &[Ternary], b: &[Ternary]) -> Ternary {
    // The variants are numbered 0, 1, 2 in the order -1, 0, +1.
    let value = |t: Ternary| t as i8 - 1;
    let sum: i64 = a
        .chunks(4096)
        .zip(b.chunks(4096))
        .map(|(a, b)| {
            let part: i32 = a
                .iter()
                .zip(b)
                .map(|(&x, &y)| i32::from(value(x) * value(y)))
                .sum();
            i64::from(part)
        })
        .sum();
    match sum.rem_euclid(3) {
        0 => Neutral,
        1 => Positive,
        _ => Negative,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn trits(n: usize) -> impl Strategy<Value = Vec<Ternary>> {
        proptest::collection::vec(
            prop_oneof![Just(Negative), Just(Neutral), Just(Positive)],
            n..=n,
        )
    }

    /// The definition, one trit at a time.
    fn slow_dot(a: impl Iterator<Item = Ternary>, b: impl Iterator<Item = Ternary>) -> Ternary {
        a.zip(b).fold(Neutral, |sum, (x, y)| sum + x * y)
    }

    #[test]
    fn a_word_adds_like_a_trit() {
        let word = |t| Word {
            pos: u64::from(t == Positive),
            neg: u64::from(t == Negative),
        };
        for a in [Negative, Neutral, Positive] {
            assert_eq!(a as i8 - 1, i8::from(a));
            for b in [Negative, Neutral, Positive] {
                let sum = word(a).plus(word(b));
                assert_eq!((sum.pos, sum.neg), (word(a + b).pos, word(a + b).neg));
            }
        }
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(48))]

        // Sizes on both sides of a word, a group and the table threshold.
        #[test]
        fn matmul_follows_the_definition(
            (rows, inner, cols, a, b) in (0usize..70, 0usize..11, 0usize..140)
                .prop_flat_map(|(r, i, c)| (Just(r), Just(i), Just(c), trits(r * i), trits(i * c)))
        ) {
            let fast = matmul(&a, &b, rows, inner, cols);
            prop_assert_eq!(fast.len(), rows * cols);
            for r in 0..rows {
                for c in 0..cols {
                    let row = a[r * inner..(r + 1) * inner].iter().copied();
                    let col = (0..inner).map(|k| b[k * cols + c]);
                    prop_assert_eq!(fast[r * cols + c], slow_dot(row, col));
                }
            }
        }

        #[test]
        fn dot_follows_the_definition((a, b) in (0usize..9000).prop_flat_map(|n| (trits(n), trits(n)))) {
            prop_assert_eq!(dot(&a, &b), slow_dot(a.iter().copied(), b.iter().copied()));
        }
    }
}
