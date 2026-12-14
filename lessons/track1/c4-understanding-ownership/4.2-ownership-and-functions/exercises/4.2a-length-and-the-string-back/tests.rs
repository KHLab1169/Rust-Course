//! Hidden tests for exercise 4.2a, "Length and the string back".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// The string and its length
#[test]
fn case_01() {
    assert_eq!(calculate_length(String::from("ownership")), (String::from("ownership"), 9), "calculate_length(\"ownership\")");
}

/// Comes back unchanged
#[test]
fn case_02() {
    assert_eq!(calculate_length(String::from("  padded  ")), (String::from("  padded  "), 10), "calculate_length(\"  padded  \")");
}

/// Empty
#[test]
fn case_03() {
    assert_eq!(calculate_length(String::new()), (String::new(), 0), "calculate_length(\"\")");
}
