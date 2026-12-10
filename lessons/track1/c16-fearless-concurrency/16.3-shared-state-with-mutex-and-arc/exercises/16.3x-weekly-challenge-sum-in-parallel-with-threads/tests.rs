//! Hidden tests for exercise 16.3x, "Weekly challenge: Sum in parallel with threads".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Small
#[test]
fn case_01() {
    assert_eq!(parallel_sum(vec![1, 2, 3, 4, 5], 2), 15);
}

/// A thousand
#[test]
fn case_02() {
    assert_eq!(parallel_sum((1..=1000).collect(), 4), 500500);
}

/// More parts than items
#[test]
fn case_03() {
    assert_eq!(parallel_sum(vec![7, 8], 5), 15);
}

/// Empty
#[test]
fn case_04() {
    assert_eq!(parallel_sum(Vec::new(), 3), 0);
}
