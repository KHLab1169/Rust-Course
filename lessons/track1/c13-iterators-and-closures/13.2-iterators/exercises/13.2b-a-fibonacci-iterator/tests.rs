//! Hidden tests for exercise 13.2b, "A Fibonacci iterator".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// The first ten
#[test]
fn case_01() {
    let ten: Vec<u64> = Fib::new().take(10).collect();
    assert_eq!(ten, vec![0, 1, 1, 2, 3, 5, 8, 13, 21, 34], "Fib::new().take(10)");
}

/// Starts again from 0
#[test]
fn case_02() {
    let mut first = Fib::new();
    first.next();
    first.next();
    assert_eq!(Fib::new().next(), Some(0), "the first number of a new Fib, after another one was used");
}

/// Keeps going
#[test]
fn case_03() {
    assert_eq!(Fib::new().nth(50), Some(12586269025), "Fib::new().nth(50)");
}

/// First over a limit
#[test]
fn case_04() {
    assert_eq!(first_over(1_000_000), Some(1346269), "first_over(1_000_000)");
    assert_eq!(first_over(0), Some(1), "first_over(0)");
    assert_eq!(first_over(13), Some(21), "first_over(13): over means strictly greater");
}
