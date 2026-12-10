//! Hidden tests for exercise 13.3x, "Weekly challenge: A pass list with iterators".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Example
#[test]
fn case_01() {
    assert_eq!(pass_list(&[("ana", 72), ("bo", 40), ("cy", 91)], 50), vec!["cy: 91", "ana: 72"]);
}

/// Pass mark is inclusive
#[test]
fn case_02() {
    assert_eq!(pass_list(&[("dee", 50)], 50), vec!["dee: 50"]);
}

/// Stable ties
#[test]
fn case_03() {
    assert_eq!(pass_list(&[("x", 60), ("y", 80), ("z", 60)], 0), vec!["y: 80", "x: 60", "z: 60"]);
}

/// Nobody passes
#[test]
fn case_04() {
    assert!(pass_list(&[("bo", 10)], 50).is_empty());
}
