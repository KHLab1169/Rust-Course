//! Hidden tests for exercise 3.5x, "Weekly challenge: FizzBuzz, counted".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Up to 15
#[test]
fn case_01() {
    assert_eq!(fizz_counts(15), (4, 2, 1), "fizz_counts(15)");
}

/// Up to 5
#[test]
fn case_02() {
    assert_eq!(fizz_counts(5), (1, 1, 0), "fizz_counts(5)");
}

/// Zero
#[test]
fn case_03() {
    assert_eq!(fizz_counts(0), (0, 0, 0), "fizz_counts(0)");
}

/// Up to 100
#[test]
fn case_04() {
    assert_eq!(fizz_counts(100), (27, 14, 6), "fizz_counts(100)");
}
