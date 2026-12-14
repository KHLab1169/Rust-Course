//! Hidden tests for exercise 8.1b, "Remove the duplicates".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Keeps the first of each
#[test]
fn case_01() {
    assert_eq!(dedup_keep_order(&[3, 1, 3, 2, 1]), vec![3, 1, 2], "dedup_keep_order(&[3, 1, 3, 2, 1])");
}

/// Repeats that aren't neighbours
#[test]
fn case_02() {
    assert_eq!(dedup_keep_order(&[1, 2, 1]), vec![1, 2], "dedup_keep_order(&[1, 2, 1])");
}

/// Nothing to remove, or nothing at all
#[test]
fn case_03() {
    assert_eq!(dedup_keep_order(&[5, 4, 3]), vec![5, 4, 3], "dedup_keep_order(&[5, 4, 3])");
    assert_eq!(dedup_keep_order(&[]), Vec::<i32>::new(), "dedup_keep_order(&[])");
}
