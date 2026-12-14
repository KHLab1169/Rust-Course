//! Hidden tests for exercise 8.1a, "Statistics".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Median of an odd count
#[test]
fn case_01() {
    assert_eq!(median(&mut [3, 7, 1, 7, 2]), Some(3.0), "median of [3, 7, 1, 7, 2]");
    assert_eq!(median(&mut [9]), Some(9.0), "median of [9]");
}

/// Median of an even count
#[test]
fn case_02() {
    assert_eq!(median(&mut [4, 1, 3, 2]), Some(2.5), "median of [4, 1, 3, 2]");
}

/// Mode
#[test]
fn case_03() {
    assert_eq!(mode(&[3, 7, 1, 7, 2]), Some(7), "mode of [3, 7, 1, 7, 2]");
    assert_eq!(mode(&[9]), Some(9), "mode of [9]");
}

/// A tie goes to the smallest
#[test]
fn case_04() {
    assert_eq!(mode(&[5, 1, 5, 1]), Some(1), "mode of [5, 1, 5, 1]");
}

/// Empty
#[test]
fn case_05() {
    assert_eq!(median(&mut []), None, "median of []");
    assert_eq!(mode(&[]), None, "mode of []");
}
