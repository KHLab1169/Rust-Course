//! Hidden tests for exercise 11.1b, "Should panic, precisely".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Your tests pass on the correct code
#[test]
fn case_01() {
}

/// Catches: lets a score of zero through
#[test]
fn case_02() {
}

/// Catches: zero gets the high-score message
#[test]
fn case_03() {
}

/// Catches: high scores get a different message
#[test]
fn case_04() {
}

/// Catches: rejects a score of exactly 100
#[test]
fn case_05() {
}
