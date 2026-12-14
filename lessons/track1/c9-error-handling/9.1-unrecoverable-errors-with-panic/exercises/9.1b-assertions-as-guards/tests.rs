//! Hidden tests for exercise 9.1b, "Assertions as guards".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn check(part: u32, whole: u32, want: f64) {
    let got = percentage(part, whole);
    assert!((got - want).abs() < 1e-9, "percentage({part}, {whole}) returned {got}, expected {want}");
}

/// Good values
#[test]
fn case_01() {
    check(3, 8, 37.5);
    check(1, 4, 25.0);
}

/// Nothing and everything
#[test]
fn case_02() {
    check(0, 5, 0.0);
    check(5, 5, 100.0);
}

/// Zero whole panics
#[test]
#[should_panic(expected = "whole must not be zero")]
fn case_03() {
    percentage(1, 0);
}
