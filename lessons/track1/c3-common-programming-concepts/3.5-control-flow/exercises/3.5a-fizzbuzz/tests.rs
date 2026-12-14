//! Hidden tests for exercise 3.5a, "FizzBuzz".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Plain numbers
#[test]
fn case_01() {
    assert_eq!(fizzbuzz(1), "1", "fizzbuzz(1)");
    assert_eq!(fizzbuzz(7), "7", "fizzbuzz(7)");
}

/// Multiples of 3
#[test]
fn case_02() {
    assert_eq!(fizzbuzz(3), "Fizz", "fizzbuzz(3)");
    assert_eq!(fizzbuzz(9), "Fizz", "fizzbuzz(9)");
}

/// Multiples of 5
#[test]
fn case_03() {
    assert_eq!(fizzbuzz(5), "Buzz", "fizzbuzz(5)");
    assert_eq!(fizzbuzz(10), "Buzz", "fizzbuzz(10)");
}

/// Multiples of both
#[test]
fn case_04() {
    assert_eq!(fizzbuzz(15), "FizzBuzz", "fizzbuzz(15)");
    assert_eq!(fizzbuzz(30), "FizzBuzz", "fizzbuzz(30)");
}
