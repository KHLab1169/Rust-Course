//! Hidden tests for exercise 9.3c, "Practice: A type that can't be wrong".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Valid values
#[test]
fn case_01() {
    assert_eq!(Percentage::new(15).unwrap().value(), 15);
    assert_eq!(Percentage::new(0).unwrap().value(), 0);
    assert_eq!(Percentage::new(100).unwrap().value(), 100);
}

/// Out of range
#[test]
fn case_02() {
    assert_eq!(Percentage::new(120).err(), Some("120 is not between 0 and 100".to_string()));
    assert_eq!(Percentage::new(-1).err(), Some("-1 is not between 0 and 100".to_string()));
}

/// Percentage of
#[test]
fn case_03() {
    assert_eq!(Percentage::new(15).unwrap().of(200.0), 30.0);
}
