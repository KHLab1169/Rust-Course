//! Hidden tests for exercise 13.3c, "Practice: Windows and zips".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Increases
#[test]
fn case_01() {
    assert_eq!(increases(&[1, 3, 2, 4, 5]), 3);
    assert_eq!(increases(&[2, 2, 2]), 0, "Equal neighbours don't count");
}

/// Too short
#[test]
fn case_02() {
    assert_eq!(increases(&[]), 0);
    assert_eq!(increases(&[7]), 0);
}

/// Pairwise differences
#[test]
fn case_03() {
    assert_eq!(pairwise_diffs(&[1, 2, 3], &[4, 4]), vec![3, 2]);
    assert_eq!(pairwise_diffs(&[], &[1]), Vec::<i32>::new());
}
