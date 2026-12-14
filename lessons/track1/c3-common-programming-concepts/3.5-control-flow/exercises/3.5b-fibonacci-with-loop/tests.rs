//! Hidden tests for exercise 3.5b, "Fibonacci with loop".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// The first few
#[test]
fn case_01() {
    assert_eq!(fib(0), 0, "fib(0)");
    assert_eq!(fib(1), 1, "fib(1)");
    assert_eq!(fib(2), 1, "fib(2)");
    assert_eq!(fib(10), 55, "fib(10)");
}

/// Too big for a u32
#[test]
fn case_02() {
    assert_eq!(fib(50), 12586269025, "fib(50)");
    assert_eq!(fib(60), 1548008755920, "fib(60)");
}
