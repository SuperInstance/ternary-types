use ternary_types::trits::{N, P, Z};
use ternary_types::{PackedTrits, Ternary, TernaryMatrix, TritVector};

fn main() {
    // Z3 arithmetic: +1 + +1 = -1 (mod 3), not +2.
    println!("P+P={} P*N={}", P + P, P * N);
    assert_eq!(P + P, N);

    let v = TritVector::new(&[P, N, Z, P]);
    println!(
        "v={:?} dot(v,v)={} hamming={}",
        v.as_slice(),
        v.dot(&v),
        v.hamming_distance(&TritVector::new(&[Z, Z, Z, Z]))
    );

    let m = TernaryMatrix::from_slice(2, 4, &[P, P, P, P, P, N, Z, P]);
    println!("matvec={:?}", m.matvec(&v).as_slice());

    // 32 trits pack into one u64 at 2 bits each (theoretical min log2(3)=1.585).
    let trits: Vec<Ternary> = (0..32).map(|i| [N, Z, P][i % 3]).collect();
    let packed = PackedTrits::pack(&trits).expect("32 trits fit");
    println!(
        "packed 32 trits into {:#018x}; roundtrip ok={}",
        packed.bits(),
        packed.unpack() == trits.as_slice()
    );
    assert_eq!(packed.unpack(), trits.as_slice());
    println!("try_from(5) is_err={}", Ternary::try_from(5_i8).is_err());
}
