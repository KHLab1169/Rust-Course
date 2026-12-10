//! Hidden tests for exercise 3.3w, "Warm-up: The largest of five".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Largest in the middle
#[test]
fn case_01() {
    assert_eq!(largest([3, 9, 2, 7, 5]), 9, "largest([3, 9, 2, 7, 5])");
}

/// Largest first
#[test]
fn case_02() {
    assert_eq!(largest([8, 1, 2, 3, 4]), 8, "largest([8, 1, 2, 3, 4])");
}

/// All negative
#[test]
fn case_03() {
    assert_eq!(largest([-4, -2, -9, -1, -7]), -1, "largest([-4, -2, -9, -1, -7])");
}
