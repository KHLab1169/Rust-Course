# A supertrait for reports

Define trait Report: Display + Debug with a default fn report(&self) -> String combining both formats, and implement it for a TestRun { passed: u32, failed: u32 } struct.

## Hints

- trait Report: std::fmt::Display + std::fmt::Debug { fn report(&self) -> String { format!("{self} / {self:?}") } }
- Derive Debug and implement Display by hand.
- impl Report for TestRun {} is enough because report has a default.

## Explanation

The supertrait bound lets the default method use {self} and {self:?}, because every implementer is guaranteed to have both. Forgetting Display on TestRun gives a clear compile error pointing at the missing bound.

## Checklist

- Define trait Report: Display + Debug with a default fn report(&self) -> String combining both formats, and implement it for a TestRun { passed: u32, failed: u32 } struct
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
