//! Hidden tests for exercise 20.2a, "Money arithmetic".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Arithmetic
#[test]
fn case_01() {
    assert_eq!(Money(1999) * 3 + Money(500), Money(6497), "Money(1999) * 3 + Money(500)");
    assert_eq!(Money(100) - Money(250), Money(-150), "Money(100) - Money(250)");
    assert_eq!(Money(250) * 0, Money(0), "Money(250) * 0");
}

/// Display
#[test]
fn case_02() {
    assert_eq!(Money(6497).to_string(), "$64.97", "Money(6497) displayed");
    assert_eq!(Money(1000).to_string(), "$10.00", "Money(1000) displayed");
}

/// Small amounts
#[test]
fn case_03() {
    assert_eq!(Money(5).to_string(), "$0.05", "Money(5) displayed");
    assert_eq!(Money(0).to_string(), "$0.00", "Money(0) displayed");
}

/// Negative amounts
#[test]
fn case_04() {
    assert_eq!((Money(100) - Money(250)).to_string(), "-$1.50", "Money(-150) displayed");
    assert_eq!(Money(-50).to_string(), "-$0.50", "Money(-50) displayed");
}
