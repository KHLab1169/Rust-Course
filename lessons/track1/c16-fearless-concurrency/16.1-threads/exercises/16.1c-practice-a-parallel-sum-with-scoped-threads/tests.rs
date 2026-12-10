//! Hidden tests for exercise 16.1c, "Practice: A parallel sum with scoped threads".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Sum of 1 to 100
#[test]
fn case_01() {
    let v: Vec<i64> = (1..=100).collect();
    assert_eq!(parallel_sum(&v, 4), 5050);
    assert_eq!(parallel_sum(&v, 1), 5050);
    assert_eq!(parallel_sum(&v, 7), 5050, "100 values in 7 parts");
}

/// More parts than values
#[test]
fn case_02() {
    assert_eq!(parallel_sum(&[1, 2, 3], 10), 6);
}

/// Empty
#[test]
fn case_03() {
    assert_eq!(parallel_sum(&[], 3), 0);
}
