//! Hidden tests for exercise 1.2c, "Practice: Hello, anyone".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// A name
#[test]
fn case_01() {
    assert_eq!(greeting("Ada"), "Hello, Ada!", "greeting(\"Ada\")");
}

/// Another name
#[test]
fn case_02() {
    assert_eq!(greeting("Ferris"), "Hello, Ferris!", "greeting(\"Ferris\")");
}

/// Two words
#[test]
fn case_03() {
    assert_eq!(greeting("Grace Hopper"), "Hello, Grace Hopper!", "greeting(\"Grace Hopper\")");
}
