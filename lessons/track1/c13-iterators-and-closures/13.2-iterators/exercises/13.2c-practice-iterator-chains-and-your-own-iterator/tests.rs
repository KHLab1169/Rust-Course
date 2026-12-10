//! Hidden tests for exercise 13.2c, "Practice: Iterator chains and your own iterator".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Odd squares
#[test]
fn case_01() {
    assert_eq!(sum_of_odd_squares(&[1, 2, 3]), 10);
    assert_eq!(sum_of_odd_squares(&[-3, 4]), 9, "-3 is odd");
    assert_eq!(sum_of_odd_squares(&[]), 0);
}

/// Top names
#[test]
fn case_02() {
    let s = [("ada", 90), ("ben", 70), ("cy", 95), ("dee", 90)];
    assert_eq!(top_names(&s, 80), vec!["cy", "ada", "dee"], "Highest first; ada and dee tie and keep their order");
}

/// Collatz iterator
#[test]
fn case_03() {
    assert_eq!(Collatz::new(6).collect::<Vec<_>>(), vec![6, 3, 10, 5, 16, 8, 4, 2, 1]);
    assert_eq!(Collatz::new(1).collect::<Vec<_>>(), vec![1]);
}

/// Works with adaptors
#[test]
fn case_04() {
    assert_eq!(Collatz::new(27).count(), 112);
    assert_eq!(Collatz::new(27).max(), Some(9232));
}
