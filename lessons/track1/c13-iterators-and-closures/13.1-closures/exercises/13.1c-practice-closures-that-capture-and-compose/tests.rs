//! Hidden tests for exercise 13.1c, "Practice: Closures that capture and compose".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Adder
#[test]
fn case_01() {
    let add5 = make_adder(5);
    assert_eq!(add5(10), 15);
    assert_eq!(add5(-5), 0);
}

/// Compose order
#[test]
fn case_02() {
    let f = compose(make_adder(1), |x| x * 10);
    assert_eq!(f(4), 50, "compose(add 1, times 10)(4) is (4 + 1) * 10");
}

/// Apply n times
#[test]
fn case_03() {
    assert_eq!(apply_n(|x| x * 2, 1, 10), 1024);
    assert_eq!(apply_n(make_adder(3), 0, 4), 12);
    assert_eq!(apply_n(|x| x * 2, 7, 0), 7);
}
