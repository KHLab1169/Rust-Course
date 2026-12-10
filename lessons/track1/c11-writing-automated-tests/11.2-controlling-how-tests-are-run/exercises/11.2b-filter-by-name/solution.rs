#[cfg(test)]
mod tests {
    #[test] fn add_one() { assert_eq!(1 + 1, 2); }
    #[test] fn add_two() { assert_eq!(2 + 2, 4); }
    #[test] fn sub_one() { assert_eq!(3 - 1, 2); }
    #[test] fn mul_two() { assert_eq!(3 * 2, 6); }

    #[test]
    #[should_panic(expected = "divide by zero")]
    fn div_by_zero_panics() {
        let zero = std::hint::black_box(0);
        let _ = 1 / zero;
    }
}
// cargo test add                                        -> 2 tests
// cargo test tests::div_by_zero_panics -- --exact       -> 1 test