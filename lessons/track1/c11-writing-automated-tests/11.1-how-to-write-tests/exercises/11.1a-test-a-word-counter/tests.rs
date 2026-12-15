//! Hidden tests for exercise 11.1a, "Test a word counter".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Your tests pass on the correct code
#[test]
fn case_01() {
}

/// Catches: counts lines, not words
#[test]
fn case_02() {
}

/// Catches: breaks at every single space
#[test]
fn case_03() {
}

/// Catches: says an empty string has one word
#[test]
fn case_04() {
}

/// Catches: only spaces separate words, not newlines
#[test]
fn case_05() {
}
