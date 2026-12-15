//! Hidden tests for exercise A10.3b, "Debug a wrong answer".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Different values
#[test]
fn case_01() {
    assert_eq!(second_largest(&[1, 9, 4]), Some(4), "second_largest(&[1, 9, 4])");
    assert_eq!(second_largest(&[-3, -1, -2]), Some(-2), "second_largest(&[-3, -1, -2])");
}

/// Repeated largest
#[test]
fn case_02() {
    assert_eq!(second_largest(&[5, 5, 3]), Some(3), "second_largest(&[5, 5, 3])");
    assert_eq!(second_largest(&[8, 1, 8, 1, 8]), Some(1), "second_largest(&[8, 1, 8, 1, 8])");
}

/// Short slices
#[test]
fn case_03() {
    assert_eq!(second_largest(&[7]), None, "second_largest(&[7])");
    assert_eq!(second_largest(&[]), None, "second_largest(&[])");
}

/// All the same
#[test]
fn case_04() {
    assert_eq!(second_largest(&[2, 2]), None, "second_largest(&[2, 2])");
}
