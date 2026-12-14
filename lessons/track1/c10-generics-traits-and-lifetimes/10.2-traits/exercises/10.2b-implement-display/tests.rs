//! Hidden tests for exercise 10.2b, "Implement Display".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Dollars and cents
#[test]
fn case_01() {
    assert_eq!(Money { cents: 1205 }.to_string(), "$12.05", "Money {{ cents: 1205 }}");
}

/// Negative
#[test]
fn case_02() {
    assert_eq!(Money { cents: -310 }.to_string(), "-$3.10", "Money {{ cents: -310 }}");
    assert_eq!(Money { cents: -5 }.to_string(), "-$0.05", "Money {{ cents: -5 }}");
}

/// Less than a dollar
#[test]
fn case_03() {
    assert_eq!(Money { cents: 5 }.to_string(), "$0.05", "Money {{ cents: 5 }}");
    assert_eq!(Money { cents: 0 }.to_string(), "$0.00", "Money {{ cents: 0 }}");
}
