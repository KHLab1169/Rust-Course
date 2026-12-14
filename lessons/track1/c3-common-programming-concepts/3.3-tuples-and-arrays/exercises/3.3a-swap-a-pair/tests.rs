//! Hidden tests for exercise 3.3a, "Swap a pair".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Seven
#[test]
fn case_01() {
    assert_eq!(swap((7, String::from("seven"))), (String::from("seven"), 7), "swap((7, \"seven\"))");
}

/// Another pair
#[test]
fn case_02() {
    assert_eq!(swap((2, String::from("two"))), (String::from("two"), 2), "swap((2, \"two\"))");
    assert_eq!(swap((-1, String::from("minus one"))), (String::from("minus one"), -1), "swap((-1, \"minus one\"))");
}

/// Empty name
#[test]
fn case_03() {
    assert_eq!(swap((0, String::new())), (String::new(), 0), "swap((0, \"\"))");
}
