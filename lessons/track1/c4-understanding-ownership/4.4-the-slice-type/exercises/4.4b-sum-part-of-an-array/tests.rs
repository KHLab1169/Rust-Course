//! Hidden tests for exercise 4.4b, "Sum part of an array".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// The whole array and part of it
#[test]
fn case_01() {
    let arr = [3, 1, 4, 1, 5, 9];
    assert_eq!(sum(&arr), 23, "sum(&[3, 1, 4, 1, 5, 9])");
    assert_eq!(sum(&arr[..3]), 8, "sum(&arr[..3])");
}

/// Negative numbers
#[test]
fn case_02() {
    assert_eq!(sum(&[-2, 5]), 3, "sum(&[-2, 5])");
}

/// Empty
#[test]
fn case_03() {
    assert_eq!(sum(&[]), 0, "sum(&[])");
}
