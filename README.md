# Ternary Types

A **ternary type** is a lightweight Rust enum representing the three balanced-ternary states: `Negative (−1)`, `Neutral (0)`, and `Positive (+1)`. This crate provides the foundational type used across the SuperInstance ecosystem, with mod-3 arithmetic, small vector and matrix types, conversion traits, and optional `serde` serialization. It needs no dependencies by default and contains no `unsafe` code.

## Install

```sh
cargo add ternary-types
```

or in Cargo.toml:

```toml
[dependencies]
ternary-types = "0.3.3"
```

Latest release: **0.3.3** — [docs.rs](https://docs.rs/ternary-types) · [source](https://github.com/SuperInstance/ternary-types) · [CHANGELOG](CHANGELOG.md)

## Version history

| Version | Released | What changed |
|---|---|---|
| 0.3.3 | 2026-12-27 | Textbook documentation pass: limitations, measured worked example, corrected complexity. No API change. |
| 0.3.2 | 2026-12-25 | Documentation: install instructions and version history. |
| 0.3.1 | 2026-12-25 | Matrix and matrix-vector multiplication work on bit planes, sixty-four trits at a time; results unchanged. |
| 0.3.0 | 2026-12-24 | Released 2026-12-24. |


```toml
[dependencies]
ternary-types = "0.3"
```

```rust
use ternary_types::Ternary::{Negative, Neutral, Positive};

assert_eq!(Positive * Negative, Negative);
assert_eq!(Positive + Positive, Negative); // arithmetic is mod 3
assert_eq!(-Neutral, Neutral);
```

## Why It Matters

Every ternary crate in SuperInstance needs a common type for trit values. Without a shared definition, each crate reimplements the enum, leading to incompatibilities and conversion boilerplate. `ternary-types` is that shared definition — a single, small crate that depends on nothing (not even `serde` by default). It provides the three-state enum, conversions from the signed integer types, arithmetic, display, and error handling. It builds as `no_std` (with `alloc`) when default features are off, and the optional `serde` feature allows wire serialization when needed. This crate is the type-theoretic foundation stone of the entire ternary stack.

## How It Works

### The Ternary Enum

```rust
pub enum Ternary {
    Negative,  // -1
    Neutral,   //  0
    Positive,  // +1
}
```

### Conversion Table

| From → To | `Ternary` | `i8` |
|-----------|----------|------|
| `Negative` | `Ternary::Negative` | `−1` |
| `Neutral` | `Ternary::Neutral` | `0` |
| `Positive` | `Ternary::Positive` | `+1` |

### Arithmetic

`+`, `-`, `*` and unary `-` work in Z₃, the integers mod 3, written with the digits −1, 0, +1:

| `+` | −1 | 0 | +1 |   | `×` | −1 | 0 | +1 |
|-----|----|---|----|---|-----|----|---|----|
| **−1** | +1 | −1 | 0 |   | **−1** | +1 | 0 | −1 |
| **0** | −1 | 0 | +1 |   | **0** | 0 | 0 | 0 |
| **+1** | 0 | +1 | −1 |   | **+1** | −1 | 0 | +1 |

The tests check every value, pair and triple against integer arithmetic mod 3.

### Trait Implementations

- **`From<Ternary>` for `i8`**: Infallible — every `Ternary` maps to exactly one `i8`.
- **`TryFrom<i8/i16/i32/i64/isize>` for `Ternary`**: Fails for any value not in {−1, 0, 1}, returning `TernaryError::InvalidValue(value)`.
- **`Add`, `Sub`, `Mul`**: mod 3, as above.
- **`Neg`**: `−Negative = Positive`, `−Positive = Negative`, `−Neutral = Neutral`.
- **`Display`**: `"-1"`, `"0"`, `"+1"`.

### Derives

`Ternary` derives: `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash`. The ordering is `Negative < Neutral < Positive`, consistent with the integer mapping.

### Serde Support

Behind the `serde` feature flag:
```toml
[dependencies]
ternary-types = { version = "0.3", features = ["serde"] }
```

`Ternary` serializes as its variant name: `"Negative"`, `"Neutral"`, `"Positive"`. (`Display` is what prints `-1`, `0`, `+1`.) Binary formats that number variants use 0, 1, 2 in that order. Tests pin both. `TritVector`, `TernaryMatrix` and `PackedTrits` do not implement serde.

### Vectors, Matrices, Packing

```rust
use ternary_types::trits::{N, P, Z};
use ternary_types::{PackedTrits, TernaryMatrix, TritVector};

let v = TritVector::new(&[P, N, Z]);
assert_eq!(v.dot(&v), N); // 1 + 1 + 0 = 2, which is -1 mod 3

let m = TernaryMatrix::from_slice(1, 3, &[P, P, P]);
assert_eq!(m.matvec(&v).as_slice(), &[Z]);

// Up to 32 trits in one u64, 2 bits each
let packed = PackedTrits::pack(v.as_slice()).unwrap();
assert_eq!(packed.unpack(), v.as_slice());
```

Operations on two vectors need equal lengths and matrix products need compatible shapes; both panic otherwise. `set` returns `false` and changes nothing when the position is out of range.

### Complexity

Scalar operations are O(1); `Ternary` is `Copy` and one byte. Vector
operations are O(n). Matrix and matrix-vector products are computed on
two bit planes (one `u64` of `+1`s, one of `-1`s), sixty-four trits at
a time, with a Four-Russians table for larger products
(Boothby & Bradshaw 2009); the arithmetic count is still O(mnp) for an
m×n by n×p product, with a much smaller constant than the scalar loop.
Storage is one byte per trit unpacked, 2 bits per trit in
`PackedTrits` — against an information-theoretic floor of
log2(3) ≈ 1.585 bits, so packing wastes about 26% over optimal
base-3 packing in exchange for O(1) random access.

## Quick Start

```rust
use ternary_types::Ternary;

fn main() {
    let a = Ternary::Positive;
    let b = Ternary::Negative;

    // Convert to integer
    assert_eq!(i8::from(a), 1);
    assert_eq!(i8::from(b), -1);

    // Convert from integer
    let c = Ternary::try_from(0_i8).unwrap();
    assert_eq!(c, Ternary::Neutral);

    // Negation
    assert_eq!(-a, Ternary::Negative);
    assert_eq!(-b, Ternary::Positive);
    assert_eq!(-Ternary::Neutral, Ternary::Neutral);

    // Ordering
    assert!(Ternary::Negative < Ternary::Neutral);
    assert!(Ternary::Neutral < Ternary::Positive);

    // Display
    println!("{}", a);  // "+1"
    println!("{}", b);  // "-1"

    // Error on invalid conversion
    assert!(Ternary::try_from(5_i8).is_err());
}
```

```bash
cargo build
cargo test
cargo test --all-features
```

## API

| Item | Kind | Description |
|------|------|-------------|
| `Ternary` | enum | `Negative`, `Neutral`, `Positive` |
| `TernaryError` | enum | `InvalidValue(i64)` (non-exhaustive) |
| `TernaryResult<T>` | alias | `Result<T, TernaryError>` |
| `TritVector` | struct | Vector of trits: `dot`, `add`, `mul`, `negate`, `hamming_distance`, `pack` |
| `TernaryMatrix` | struct | Row-major matrix: `matmul`, `matvec`, `transpose` |
| `PackedTrits` | struct | Up to `TRITS_PER_U64` (32) trits in a `u64` |
| `TritIterator`, `trits_to_bytes` | struct, fn | Bytes to trits and back |
| `TernaryConvertible`, `f64_slice_to_trits`, `i8_slice_to_trits` | trait, fns | Lossy conversion: what cannot be classified becomes `Neutral` |
| `trits`, `z3` | modules | Short names for the three variants |
| `serde::{Serialize, Deserialize}` | feature | `Ternary` only, behind `"serde"` |

A longer walk from a real problem to the "a-ha" moment is in [docs/TUTORIAL.md](docs/TUTORIAL.md).

Minimum supported Rust version: see `rust-version` in `Cargo.toml`.

## Worked example (measured)

`cargo run --example worked_example` prints:

```text
P+P=-1 P*N=-1
v=[Positive, Negative, Neutral, Positive] dot(v,v)=0 hamming=3
matvec=[Positive, Neutral]
packed 32 trits into 0x2492492492492492; roundtrip ok=true
try_from(5) is_err=true
```

Two things to notice. `dot(v, v) = 0`, not 3: the products are
`1 + 1 + 0 + 1 = 3`, and `3 mod 3 = 0` — Z3 dot products are not
norms and say nothing about magnitude. And the packed word
`0x2492...` is the repeating 2-bit pattern of `[N, Z, P]`; 32 trits
is the most one `u64` holds at 2 bits each.

## Limitations

- **Arithmetic is mod 3, always.** `+`, `-`, `*` and `dot` wrap in Z3.
  If you want ordinary integer sums or counts, convert with
  `to_i32()` first and add in `i32`.
- **Shape errors panic.** Vector operations require equal lengths and
  matrix products compatible shapes; both panic rather than return a
  `Result`. `get`/`set` are the checked exceptions (`Option`/`bool`).
- **`PackedTrits` caps at 32 trits** and `pack` returns `None` above
  that; longer sequences need chunking by the caller.
- **Serde covers `Ternary` only** — not `TritVector`,
  `TernaryMatrix`, or `PackedTrits`.
- **Lossy conversions are silent.** `f64_slice_to_trits` /
  `i8_slice_to_trits` map anything unclassifiable to `Neutral`;
  `Ternary::from_i8`-style panicking conversion exists alongside the
  checked `TryFrom`. Choose deliberately.
- `no_std` builds still need `alloc` (vectors and matrices heap-allocate).

## Architecture Notes

`ternary-types` is the shared definition of `{-1, 0, +1}` for the
SuperInstance ternary family: the trit, its Z3 arithmetic, and the
containers every consumer needs, with algorithms in separate crates
([`ternary-lattice`](https://crates.io/crates/ternary-lattice) for
readable Z3 linear algebra,
[`ternary-hash`](https://crates.io/crates/ternary-hash) for hashing
and sketches, [`ternary-matrix`](https://crates.io/crates/ternary-matrix)
and [`ternary-tensor`](https://crates.io/crates/ternary-tensor) for
larger arrays). Keeping the type in one dependency-free crate is what
lets those crates exchange values without conversion boilerplate.

## References

1. Knuth, D. E. (1981). *TAOCP Vol. 2*, Section 4.1. — Balanced ternary number system.
2. Rust Reference. "Enumerations." — The `enum` construct and derive macros.
3. Boothby, E., Bradshaw, R. (2009). "Bitslicing and the Method of
   Four Russians Over Larger Finite Fields." arXiv:0901.1413. — The
   bit-plane matrix product.
4. Serde. *Serde JSON*. — Serialization framework for Rust.

## License

Licensed under the [MIT License](LICENSE).
