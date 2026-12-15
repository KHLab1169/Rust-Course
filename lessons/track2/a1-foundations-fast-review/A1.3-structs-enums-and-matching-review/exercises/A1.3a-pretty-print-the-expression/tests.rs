//! Hidden tests for exercise A1.3a, "Pretty-print the expression".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn num(n: f64) -> Box<Expr> {
    Box::new(Expr::Num(n))
}

/// Numbers
#[test]
fn case_01() {
    assert_eq!(Expr::Num(2.0).show(), "2", "Num(2.0)");
    assert_eq!(Expr::Num(2.5).show(), "2.5", "Num(2.5)");
}

/// Add and Mul
#[test]
fn case_02() {
    assert_eq!(Expr::Add(num(1.0), num(2.5)).show(), "(1 + 2.5)", "Add(1, 2.5)");
    assert_eq!(Expr::Mul(num(3.0), num(4.0)).show(), "(3 * 4)", "Mul(3, 4)");
}

/// Neg
#[test]
fn case_03() {
    assert_eq!(Expr::Neg(num(1.0)).show(), "-1", "Neg(1)");
}

/// Nested
#[test]
fn case_04() {
    let e = Expr::Mul(Box::new(Expr::Neg(Box::new(Expr::Add(num(2.0), num(3.0))))), num(4.0));
    assert_eq!(e.show(), "(-(2 + 3) * 4)", "Mul(Neg(Add(2, 3)), 4)");
}
