# A test-table macro

Write a macro test_cases! that turns lines like add_small: (1, 2) => 3 into separate #[test] functions calling a function add, so each case shows up by name in cargo test.

## Hints

- Match $($name:ident: ($a:expr, $b:expr) => $expected:expr),* $(,)?
- Each repetition expands to a #[test] fn $name() { assert_eq!(add($a, $b), $expected); }
- Invoke the macro inside mod tests.

## Explanation

Each case becomes its own named test, so a failure report says exactly which input broke. Crates such as rstest and test-case offer this as attribute macros.

## Checklist

- Write a macro test_cases! that turns lines like add_small: (1, 2) => 3 into separate #[test] functions calling a function add, so each case shows up by name in cargo test
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
