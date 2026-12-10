//! Hidden tests for exercise 9.1c, "Practice: Panics for bugs".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Normal use
#[test]
fn case_01() {
    assert_eq!(percent(1, 4), 25);
    assert_eq!(percent(0, 7), 0);
    assert_eq!(percent(7, 7), 100);
}

/// Zero whole panics
#[test]
#[should_panic(expected = "whole must not be zero")]
fn case_02() {
    percent(5, 0);
}

/// Part too large panics
#[test]
#[should_panic(expected = "part is larger than whole")]
fn case_03() {
    percent(9, 4);
}
