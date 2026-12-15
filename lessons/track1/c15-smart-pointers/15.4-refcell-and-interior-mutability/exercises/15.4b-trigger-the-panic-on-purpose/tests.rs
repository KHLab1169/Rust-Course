//! Hidden tests for exercise 15.4b, "Trigger the panic on purpose".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Fixed
#[test]
fn case_01() {
    assert_eq!(fixed(), 2, "fixed()");
}
