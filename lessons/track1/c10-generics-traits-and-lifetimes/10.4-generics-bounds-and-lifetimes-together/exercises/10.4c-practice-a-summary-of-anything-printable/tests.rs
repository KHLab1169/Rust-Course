//! Hidden tests for exercise 10.4c, "Practice: A summary of anything printable".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Some hidden
#[test]
fn case_01() {
    assert_eq!(summarise(&["tea", "jam", "cake", "scones"], 2), "tea, jam and 2 more");
}

/// All shown
#[test]
fn case_02() {
    assert_eq!(summarise(&[1, 2], 5), "1, 2");
    assert_eq!(summarise(&[1, 2], 2), "1, 2");
}

/// Nothing and zero
#[test]
fn case_03() {
    let none: [i32; 0] = [];
    assert_eq!(summarise(&none, 3), "nothing");
    assert_eq!(summarise(&[1.5, 2.5, 3.5], 0), "3 more");
}
