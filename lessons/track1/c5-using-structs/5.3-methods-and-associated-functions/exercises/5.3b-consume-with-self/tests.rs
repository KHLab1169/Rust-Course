//! Hidden tests for exercise 5.3b, "Consume with self".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// The report
#[test]
fn case_01() {
    let acc = Account { owner: String::from("Noor"), balance: 70 };
    assert_eq!(acc.into_report(), "Noor: 70", "the report for Noor with 70");
}

/// A negative balance
#[test]
fn case_02() {
    let acc = Account { owner: String::from("Sam"), balance: -5 };
    assert_eq!(acc.into_report(), "Sam: -5", "the report for Sam with -5");
}
