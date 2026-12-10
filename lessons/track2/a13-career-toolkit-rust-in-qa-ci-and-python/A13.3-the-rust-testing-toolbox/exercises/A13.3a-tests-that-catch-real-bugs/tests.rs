//! Hidden tests for exercise A13.3a, "Tests that catch real bugs".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Your tests pass on the correct code
#[test]
fn case_01() {
}

/// Catches: the base price covers up to 1500 g
#[test]
fn case_02() {
}

/// Catches: rounds the extra weight down instead of up
#[test]
fn case_03() {
}

/// Catches: express adds 500 instead of doubling
#[test]
fn case_04() {
}

/// Catches: free shipping also applies to express
#[test]
fn case_05() {
}

/// Catches: free shipping starts above 10000 instead of at it
#[test]
fn case_06() {
}
