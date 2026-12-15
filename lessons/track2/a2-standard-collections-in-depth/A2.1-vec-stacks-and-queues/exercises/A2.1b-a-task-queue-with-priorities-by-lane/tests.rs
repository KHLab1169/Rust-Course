//! Hidden tests for exercise A2.1b, "A task queue with priorities by lane".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Two urgent for each normal
#[test]
fn case_01() {
    assert_eq!(process(VecDeque::from([1, 2, 3]), VecDeque::from([10, 11])), vec![1, 2, 10, 3, 11], "urgent 1, 2, 3 and normal 10, 11");
    assert_eq!(
        process(VecDeque::from([1, 2, 3, 4, 5]), VecDeque::from([10, 11, 12])),
        vec![1, 2, 10, 3, 4, 11, 5, 12],
        "urgent 1 to 5 and normal 10, 11, 12"
    );
}

/// One lane empty
#[test]
fn case_02() {
    assert_eq!(process(VecDeque::from([1, 2, 3]), VecDeque::new()), vec![1, 2, 3], "urgent only");
    assert_eq!(process(VecDeque::new(), VecDeque::from([10, 11])), vec![10, 11], "normal only");
}

/// Urgent runs out
#[test]
fn case_03() {
    assert_eq!(process(VecDeque::from([1]), VecDeque::from([10, 11])), vec![1, 10, 11], "urgent 1 and normal 10, 11");
}

/// Nothing to do
#[test]
fn case_04() {
    assert!(process(VecDeque::new(), VecDeque::new()).is_empty(), "both queues empty");
}
