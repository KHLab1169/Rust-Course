//! Hidden tests for exercise 16.2a, "A worker pipeline".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Three workers
#[test]
fn case_01() {
    assert_eq!(run_workers(3), vec![(1, 5050), (2, 20100), (3, 45150)], "run_workers(3)");
}

/// Every worker reports
#[test]
fn case_02() {
    let results = run_workers(8);
    let ids: Vec<u32> = results.iter().map(|r| r.0).collect();
    assert_eq!(ids, (1..=8).collect::<Vec<u32>>(), "the ids from run_workers(8), in order");
    assert_eq!(results[7], (8, 320400), "worker 8's result");
}

/// No workers
#[test]
fn case_03() {
    assert!(run_workers(0).is_empty(), "run_workers(0) should be empty");
}
