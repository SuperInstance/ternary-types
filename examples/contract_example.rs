// Compile-verified copy of the CONTRACT.md example.
fn main() {
    use ternary_types::{Ternary, TritVector};
    assert_eq!(Ternary::Positive + Ternary::Positive, Ternary::Negative); // mod 3
    let v = TritVector::new(&[Ternary::Positive, Ternary::Neutral, Ternary::Negative]);
    assert_eq!(v.len(), 3);
}
