//! Hidden tests for exercise 11.1c, "Practice: Tests that catch bugs (leap years)".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Your tests pass on the correct code
#[test]
fn case_01() {
}

/// Catches: ignores the 100-year rule
#[test]
fn case_02() {
}

/// Catches: ignores the 400-year rule
#[test]
fn case_03() {
}

/// Catches: treats every 100th year as a leap year
#[test]
fn case_04() {
}

/// Catches: says every year is a leap year
#[test]
fn case_05() {
}
