//! Hidden tests for exercise 3.3c, "Practice: Smallest and largest".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Mixed values
#[test]
fn case_01() {
    assert_eq!(min_max([3, -1, 7, 0, 7]), (-1, 7), "min_max([3, -1, 7, 0, 7])");
}

/// All equal
#[test]
fn case_02() {
    assert_eq!(min_max([4, 4, 4, 4, 4]), (4, 4), "min_max([4; 5])");
}

/// All negative
#[test]
fn case_03() {
    assert_eq!(min_max([-9, -2, -30, -4, -5]), (-30, -2), "min_max([-9, -2, -30, -4, -5])");
}

/// Extremes at the ends
#[test]
fn case_04() {
    assert_eq!(min_max([1, 5, 6, 7, 9]), (1, 9), "min_max([1, 5, 6, 7, 9])");
    assert_eq!(min_max([9, 5, 6, 7, 1]), (1, 9), "min_max([9, 5, 6, 7, 1])");
}
