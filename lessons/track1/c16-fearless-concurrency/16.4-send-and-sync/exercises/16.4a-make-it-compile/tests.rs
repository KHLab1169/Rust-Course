//! Hidden tests for exercise 16.4a, "Make it compile".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// From zero
#[test]
fn case_01() {
    assert_eq!(add_in_threads(0), 12, "add_in_threads(0)");
}

/// From another start
#[test]
fn case_02() {
    assert_eq!(add_in_threads(5), 17, "add_in_threads(5)");
    assert_eq!(add_in_threads(-12), 0, "add_in_threads(-12)");
}
