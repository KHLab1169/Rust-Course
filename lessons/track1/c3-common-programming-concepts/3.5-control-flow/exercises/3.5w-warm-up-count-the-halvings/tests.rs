//! Hidden tests for exercise 3.5w, "Warm-up: Count the halvings".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Eight
#[test]
fn case_01() {
    assert_eq!(halvings(8), 3, "halvings(8)");
}

/// Ten rounds down
#[test]
fn case_02() {
    assert_eq!(halvings(10), 3, "halvings(10)");
}

/// Already 1
#[test]
fn case_03() {
    assert_eq!(halvings(1), 0, "halvings(1)");
}

/// A big power of two
#[test]
fn case_04() {
    assert_eq!(halvings(1024), 10, "halvings(1024)");
}
