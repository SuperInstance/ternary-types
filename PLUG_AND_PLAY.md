# PLUG_AND_PLAY — Types

> Lightweight balanced ternary enum: Negative, Neutral, Positive

## 🚀 Quick Start

Add to your `Cargo.toml`:

```toml
[dependencies]
# Not yet on crates.io? Use the git form:
ternary-types = { git = "https://github.com/SuperInstance/ternary-types" }
```

Use in your code:

```rust
use ternary_types::Ternary;

let t = Ternary::Positive;
assert_eq!(i8::from(t), 1);
assert_eq!(Ternary::try_from(0_i8).unwrap(), Ternary::Neutral);
```

## 📚 Available Documentation

| Document | Description |
|----------|-------------|
| `README.md` | Types, arithmetic tables, serialization format |
| `docs/TUTORIAL.md` | Ternary for the Rest of Us |

## 🔗 Integration

This crate is part of the [SuperInstance ternary fleet](https://github.com/SuperInstance). It defines the canonical `Ternary` type, for cross-crate compatibility.

## 📄 License

MIT OR Apache-2.0
