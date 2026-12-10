//! Hidden tests for exercise 20.2c, "Practice: Operators and newtypes".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Add millimeters
#[test]
fn case_01() {
    assert_eq!(Millimeters(300) + Millimeters(200), Millimeters(500));
}

/// Add meters
#[test]
fn case_02() {
    assert_eq!(Millimeters(500) + Meters(2), Millimeters(2500));
}

/// Display a wrapper
#[test]
fn case_03() {
    let w = Wrapper(vec!["a".to_string(), "b".to_string()]);
    assert_eq!(w.to_string(), "[a, b]");
    assert_eq!(Wrapper(vec![]).to_string(), "[]");
}
