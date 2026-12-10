//! Hidden tests for exercise 2.3c, "Practice: Too small, too big".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Too small
#[test]
fn case_01() {
    assert_eq!(feedback(50, 20), "Too small!", "feedback(50, 20)");
    assert_eq!(feedback(50, 49), "Too small!", "feedback(50, 49)");
}

/// Too big
#[test]
fn case_02() {
    assert_eq!(feedback(50, 80), "Too big!", "feedback(50, 80)");
    assert_eq!(feedback(50, 51), "Too big!", "feedback(50, 51)");
}

/// A win
#[test]
fn case_03() {
    assert_eq!(feedback(50, 50), "You win!", "feedback(50, 50)");
    assert_eq!(feedback(1, 1), "You win!", "feedback(1, 1)");
}
