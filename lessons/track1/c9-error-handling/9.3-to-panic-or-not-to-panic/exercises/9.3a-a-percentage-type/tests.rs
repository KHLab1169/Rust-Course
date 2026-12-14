//! Hidden tests for exercise 9.3a, "A percentage type".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Within range
#[test]
fn case_01() {
    let tip = money::Percentage::new(15).expect("Percentage::new(15) should be Ok");
    assert_eq!(tip.of(80.0), 12.0, "15% of 80.0");
    let all = money::Percentage::new(100).expect("Percentage::new(100) should be Ok");
    assert_eq!(all.of(80.0), 80.0, "100% of 80.0");
}

/// Zero
#[test]
fn case_02() {
    let none = money::Percentage::new(0).expect("Percentage::new(0) should be Ok");
    assert_eq!(none.of(80.0), 0.0, "0% of 80.0");
}

/// Too big
#[test]
fn case_03() {
    assert_eq!(money::Percentage::new(150).unwrap_err(), "150 is more than 100%", "Percentage::new(150)");
    assert_eq!(money::Percentage::new(101).unwrap_err(), "101 is more than 100%", "Percentage::new(101)");
}
