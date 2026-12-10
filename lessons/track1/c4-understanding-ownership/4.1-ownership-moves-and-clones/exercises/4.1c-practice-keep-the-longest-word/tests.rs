//! Hidden tests for exercise 4.1c, "Practice: Keep the longest word".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Longest word
#[test]
fn case_01() {
    let words = vec!["tea".to_string(), "coffee".to_string(), "milk".to_string()];
    assert_eq!(longest(words), "coffee", "longest([tea, coffee, milk])");
}

/// First of equals
#[test]
fn case_02() {
    let words = vec!["abc".to_string(), "xyz".to_string()];
    assert_eq!(longest(words), "abc", "longest([abc, xyz])");
}

/// Empty vector
#[test]
fn case_03() {
    assert_eq!(longest(Vec::new()), "", "longest([])");
}
