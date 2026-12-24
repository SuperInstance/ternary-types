//! The serialized form of `Ternary` is part of the public contract: data
//! written by one release must be readable by the next. Do not change these.
#![cfg(feature = "serde")]

use serde_test::{assert_de_tokens, assert_tokens, Token};
use ternary_types::Ternary;

const WIRE: [(Ternary, u32, &str); 3] = [
    (Ternary::Negative, 0, "Negative"),
    (Ternary::Neutral, 1, "Neutral"),
    (Ternary::Positive, 2, "Positive"),
];

/// Self-describing formats (JSON, TOML, ...) see the variant name.
#[test]
fn json_is_the_variant_name() {
    for (t, _, name) in WIRE {
        let json = format!("\"{name}\"");
        assert_eq!(serde_json::to_string(&t).unwrap(), json);
        assert_eq!(serde_json::from_str::<Ternary>(&json).unwrap(), t);
    }
}

/// The symbolic and numeric spellings are not accepted.
#[test]
fn json_rejects_other_spellings() {
    for other in [r#""-1""#, r#""+1""#, r#""0""#, "-1", "1", r#""positive""#] {
        assert!(serde_json::from_str::<Ternary>(other).is_err(), "{other}");
    }
}

/// Compact binary formats identify a variant by its declaration index.
#[test]
fn variant_order_and_names_are_fixed() {
    for (t, index, name) in WIRE {
        assert_tokens(
            &t,
            &[Token::UnitVariant {
                name: "Ternary",
                variant: name,
            }],
        );
        assert_de_tokens(
            &t,
            &[
                Token::Enum { name: "Ternary" },
                Token::U32(index),
                Token::Unit,
            ],
        );
    }
}
