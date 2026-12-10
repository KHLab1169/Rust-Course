//! Hidden tests for exercise 15.1c, "Practice: An expression tree with Box".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Numbers and sums
#[test]
fn case_01() {
    use Expr::*;
    let e = Add(Box::new(Num(2.0)), Box::new(Mul(Box::new(Num(3.0)), Box::new(Num(4.0)))));
    assert_eq!(eval(&e), Ok(14.0));
}

/// Negation and division
#[test]
fn case_02() {
    use Expr::*;
    let e = Neg(Box::new(Div(Box::new(Num(9.0)), Box::new(Num(3.0)))));
    assert_eq!(eval(&e), Ok(-3.0));
}

/// Division by zero
#[test]
fn case_03() {
    use Expr::*;
    let e = Neg(Box::new(Div(Box::new(Num(1.0)), Box::new(Add(Box::new(Num(2.0)), Box::new(Num(-2.0)))))));
    assert_eq!(eval(&e), Err("division by zero".to_string()));
}
