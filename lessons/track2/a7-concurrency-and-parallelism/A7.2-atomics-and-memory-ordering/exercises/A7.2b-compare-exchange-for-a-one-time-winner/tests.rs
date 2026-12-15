//! Hidden tests for exercise A7.2b, "compare_exchange for a one-time winner".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// One thread
#[test]
fn case_01() {
    assert_eq!(race(1), (1, 1), "race(1)");
}

/// Exactly one winner, every time
#[test]
fn case_02() {
    for round in 0..20 {
        let (winner, wins) = race(16);
        assert_eq!(wins, 1, "the number of winners in round {round} of race(16)");
        assert!((1..=16).contains(&winner), "the winner {winner} should be one of the threads 1 to 16");
    }
}
