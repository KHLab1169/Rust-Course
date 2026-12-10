//! Hidden tests for exercise 3.5c, "Practice: Collatz steps".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Already 1
#[test]
fn case_01() {
    assert_eq!(collatz_steps(1), 0, "collatz_steps(1)");
    assert_eq!(collatz_steps(2), 1, "collatz_steps(2)");
}

/// Six
#[test]
fn case_02() {
    assert_eq!(collatz_steps(6), 8, "collatz_steps(6)");
}

/// Twenty-seven
#[test]
fn case_03() {
    assert_eq!(collatz_steps(27), 111, "collatz_steps(27)");
}
