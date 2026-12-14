//! Hidden tests for exercise 10.2a, "Describe yourself".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// A dog
#[test]
fn case_01() {
    assert_eq!(Dog { name: String::from("Rex") }.describe(), "a dog called Rex", "describing Rex");
}

/// A car
#[test]
fn case_02() {
    assert_eq!(Car { model: String::from("Civic"), year: 2019 }.describe(), "a 2019 Civic", "describing a 2019 Civic");
}

/// A number
#[test]
fn case_03() {
    assert_eq!(42.describe(), "the number 42", "42.describe()");
    assert_eq!((-3).describe(), "the number -3", "(-3).describe()");
}

/// Twice
#[test]
fn case_04() {
    assert_eq!(describe_twice(&7), "the number 7; the number 7", "describe_twice(&7)");
    assert_eq!(describe_twice(&Dog { name: String::from("Rex") }), "a dog called Rex; a dog called Rex", "describe_twice of Rex");
}
