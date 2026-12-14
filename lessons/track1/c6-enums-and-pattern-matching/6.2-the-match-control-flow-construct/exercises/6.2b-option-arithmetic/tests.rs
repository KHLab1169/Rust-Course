//! Hidden tests for exercise 6.2b, "Option arithmetic".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Dividing
#[test]
fn case_01() {
    assert_eq!(divide(10, 2), Some(5), "divide(10, 2)");
    assert_eq!(divide(7, 2), Some(3), "divide(7, 2)");
    assert_eq!(divide(0, 5), Some(0), "divide(0, 5)");
}

/// By zero
#[test]
fn case_02() {
    assert_eq!(divide(1, 0), None, "divide(1, 0)");
}

/// Describing
#[test]
fn case_03() {
    assert_eq!(describe(Some(5)), "result 5", "describe(Some(5))");
    assert_eq!(describe(None), "cannot divide by zero", "describe(None)");
}
