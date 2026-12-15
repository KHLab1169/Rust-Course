//! Hidden tests for exercise 16.1b, "Return values from threads".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Five threads
#[test]
fn case_01() {
    assert_eq!(squares(5), vec![0, 1, 4, 9, 16], "squares(5)");
}

/// In index order
#[test]
fn case_02() {
    let expected: Vec<u64> = (0..8).map(|i| i * i).collect();
    assert_eq!(squares(8), expected, "squares(8)");
}

/// No threads
#[test]
fn case_03() {
    assert!(squares(0).is_empty(), "squares(0) should be empty");
}
