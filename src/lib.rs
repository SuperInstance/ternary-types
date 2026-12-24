//! # ternary-types
//!
//! **Central dependency hub for the SuperInstance ternary fleet.**
//!
//! Core types shared by the ternary crates:
//!
//! | Type | Description |
//! |------|-------------|
//! | [`Ternary`] | The three balanced states `{-1, 0, +1}` |
//! | [`TritVector`] | Heap vector of trits (one byte each), element-wise ops |
//! | [`TernaryMatrix`] | 2D matrix of trits |
//! | [`PackedTrits`] | Up to 32 trits in a `u64`, 2 bits each |
//!
//! `+`, `-` and `*` on [`Ternary`] are arithmetic **mod 3**, so
//! `+1 + +1 = -1`. Sum [`Ternary::to_i32`] values if you want an ordinary count.
//!
//! Feature gates:
//! - `serde` — `Serialize`/`Deserialize` for [`Ternary`], as the variant name
//!   (`"Negative"`, `"Neutral"`, `"Positive"`)
//! - `std` — `std::error::Error` for [`TernaryError`] (on by default).
//!   Without it the crate is `no_std` and needs only `alloc`.

#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

mod convert;
mod iter;
mod matrix;
mod packed;
mod planes;
mod ternary;
mod trit_vector;

pub use convert::{f64_slice_to_trits, i8_slice_to_trits, TernaryConvertible};
pub use iter::{trits_to_bytes, TritIterator};
pub use matrix::TernaryMatrix;
pub use packed::{PackedTrits, TRITS_PER_U64};
pub use ternary::{Ternary, TernaryError, TernaryIter, TernaryResult};
pub use trit_vector::TritVector;

/// Pre-defined trit values for convenience.
pub mod trits {
    pub use crate::Ternary::{Negative, Neutral, Positive};

    /// Short alias for `Ternary::Negative`
    pub const N: super::Ternary = super::Ternary::Negative;
    /// Short alias for `Ternary::Neutral`
    pub const Z: super::Ternary = super::Ternary::Neutral;
    /// Short alias for `Ternary::Positive`
    pub const P: super::Ternary = super::Ternary::Positive;
}

/// The ring of integers modulo 3 (balanced), i.e. `{-1, 0, +1}`.
///
/// This is the underlying algebraic structure for all ternary operations.
pub mod z3 {
    pub use crate::Ternary::{Negative, Neutral, Positive};
}

/// Re-export the core `Ternary` at crate root for ergonomics.
pub use Ternary::{Negative, Neutral, Positive};

// Compile and run every Rust example in the Markdown docs.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;

#[cfg(doctest)]
#[doc = include_str!("../PLUG_AND_PLAY.md")]
pub struct PlugAndPlayDoctests;

#[cfg(doctest)]
#[doc = include_str!("../docs/TUTORIAL.md")]
pub struct TutorialDoctests;
