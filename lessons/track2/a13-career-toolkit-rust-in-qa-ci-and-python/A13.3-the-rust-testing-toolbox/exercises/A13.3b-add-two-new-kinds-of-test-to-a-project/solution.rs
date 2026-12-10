// tests/properties.rs
use proptest::prelude::*;
use rle::{decode, encode};

proptest! {
    #[test]
    fn round_trip(s in "[ab\u{e9}]{0,40}") {
        prop_assert_eq!(decode(&encode(&s)), s);
    }

    #[test]
    fn neighbouring_runs_differ(s in "[ab]{0,40}") {
        let runs = encode(&s);
        prop_assert!(runs.windows(2).all(|w| w[0].0 != w[1].0));
    }
}

// Coverage, then mutants:
//   cargo llvm-cov --html        # target/llvm-cov/html/index.html
//   cargo mutants                # lists "MISSED" mutants with the line and change