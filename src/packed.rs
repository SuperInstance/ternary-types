//! Low-level packed trit representation using 2 bits per trit.
//!
//! A `u64` can hold 32 trits when packed densely.

use alloc::vec::Vec;

use crate::Ternary;
use crate::Ternary::{Negative, Neutral, Positive};

/// Number of trits that fit in a single `u64`.
pub const TRITS_PER_U64: usize = 32;

/// A packed representation of trits stored in a `u64`.
///
/// Trit `i` uses bits `2i` and `2i + 1`:
///
/// | Bits | Trit      |
/// |------|-----------|
/// | `00` | `Neutral` |
/// | `01` | `Positive` |
/// | `10` | `Negative` |
/// | `11` | (invalid) |
///
/// The value is always canonical (no `11` pairs, no bits set past the length),
/// so two packs holding the same trits compare and hash equal.
///
/// ```
/// use ternary_types::trits::{N, P, Z};
/// use ternary_types::PackedTrits;
///
/// let packed = PackedTrits::pack(&[P, N, Z]).unwrap();
/// assert_eq!(packed.bits(), 0b00_10_01);
/// assert_eq!(packed.unpack(), [P, N, Z]);
/// assert!(PackedTrits::pack(&[Z; 33]).is_none());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PackedTrits {
    bits: u64,
    count: u8,
}

impl PackedTrits {
    /// Build from raw bits and a trit count.
    ///
    /// A `count` above [`TRITS_PER_U64`] is clamped to it. Bits past `count`
    /// are cleared, and the invalid pair `11` becomes `00` (`Neutral`).
    pub fn new(packed: u64, count: u8) -> Self {
        let count = count.min(TRITS_PER_U64 as u8);
        let used = match count {
            0 => 0,
            n => u64::MAX >> (64 - 2 * u32::from(n)),
        };
        let bits = packed & used;
        // Low bit of every pair that reads `11`.
        let invalid = bits & (bits >> 1) & 0x5555_5555_5555_5555;
        Self {
            bits: bits & !(invalid | (invalid << 1)),
            count,
        }
    }

    /// Pack up to 32 trits, or `None` if there are more than
    /// [`TRITS_PER_U64`].
    pub fn pack(trits: &[Ternary]) -> Option<Self> {
        if trits.len() > TRITS_PER_U64 {
            return None;
        }
        let mut bits: u64 = 0;
        for (i, t) in trits.iter().enumerate() {
            bits |= u64::from(encode_trit(*t)) << (i * 2);
        }
        Some(Self {
            bits,
            count: trits.len() as u8,
        })
    }

    /// Unpack back into a `Vec<Ternary>`.
    pub fn unpack(&self) -> Vec<Ternary> {
        let mut out = Vec::with_capacity(self.len());
        for i in 0..self.len() {
            let bits = (self.bits >> (i * 2)) & 0b11;
            out.push(decode_trit(bits));
        }
        out
    }

    /// Access the trit at index `i`.
    pub fn get(&self, i: usize) -> Option<Ternary> {
        if i >= usize::from(self.count) {
            return None;
        }
        let bits = (self.bits >> (i * 2)) & 0b11;
        Some(decode_trit(bits))
    }

    /// Set the trit at index `i`. Returns `false`, changing nothing, if `i`
    /// is out of bounds.
    pub fn set(&mut self, i: usize, t: Ternary) -> bool {
        if i >= usize::from(self.count) {
            return false;
        }
        let bits = encode_trit(t) as u64;
        let shift = i * 2;
        self.bits = (self.bits & !(0b11 << shift)) | (bits << shift);
        true
    }

    /// The number of packed trits.
    pub fn len(&self) -> usize {
        usize::from(self.count)
    }

    /// Is this empty?
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// The raw packed bits.
    pub fn bits(&self) -> u64 {
        self.bits
    }
}

/// Encode a trit to 2-bit representation.
#[inline]
fn encode_trit(t: Ternary) -> u8 {
    match t {
        Neutral => 0b00,
        Positive => 0b01,
        Negative => 0b10,
    }
}

/// Decode 2 bits to a trit. `11` cannot occur in a canonical value.
#[inline]
fn decode_trit(bits: u64) -> Ternary {
    match bits {
        0b00 => Neutral,
        0b01 => Positive,
        0b10 => Negative,
        _ => Neutral,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn roundtrip() {
        let trits = vec![Negative, Neutral, Positive, Neutral, Negative];
        let packed = PackedTrits::pack(&trits).unwrap();
        assert_eq!(packed.len(), 5);
        assert_eq!(packed.unpack(), trits);
    }

    #[test]
    fn get_set() {
        let mut packed = PackedTrits::pack(&[Neutral, Neutral, Neutral]).unwrap();
        packed.set(0, Positive);
        packed.set(2, Negative);
        assert_eq!(packed.get(0), Some(Positive));
        assert_eq!(packed.get(1), Some(Neutral));
        assert_eq!(packed.get(2), Some(Negative));
    }

    #[test]
    fn max_trits() {
        let trits: Vec<Ternary> = (0..32)
            .map(|i| match i % 3 {
                0 => Negative,
                1 => Neutral,
                _ => Positive,
            })
            .collect();
        let packed = PackedTrits::pack(&trits).unwrap();
        assert_eq!(packed.len(), 32);
        assert_eq!(packed.unpack(), trits);
    }

    #[test]
    fn empty() {
        let p = PackedTrits::new(0, 0);
        assert!(p.is_empty());
        assert!(p.unpack().is_empty());
    }
}
