//! Hidden tests for exercise 16.1a, "Parallel sum".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// One to a thousand
#[test]
fn case_01() {
    let data: Vec<u64> = (1..=1000).collect();
    assert_eq!(parallel_sum(&data, 4), 500500, "parallel_sum of 1..=1000 in 4 parts");
}

/// Uneven chunks
#[test]
fn case_02() {
    let data: Vec<u64> = (1..=1000).collect();
    assert_eq!(parallel_sum(&data, 3), 500500, "parallel_sum of 1..=1000 in 3 parts");
    let ten: Vec<u64> = (1..=10).collect();
    assert_eq!(parallel_sum(&ten, 4), 55, "parallel_sum of 1..=10 in 4 parts");
}

/// More parts than numbers
#[test]
fn case_03() {
    assert_eq!(parallel_sum(&[1, 2], 5), 3, "parallel_sum(&[1, 2], 5)");
    assert_eq!(parallel_sum(&[7], 1), 7, "parallel_sum(&[7], 1)");
}

/// Empty
#[test]
fn case_04() {
    assert_eq!(parallel_sum(&[], 4), 0, "parallel_sum(&[], 4)");
}
