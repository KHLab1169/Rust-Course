//! Hidden tests for exercise 8.3w, "Warm-up: Count the letters".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Repeated letters
#[test]
fn case_01() {
    assert_eq!(letter_counts("aab"), HashMap::from([('a', 2), ('b', 1)]), "letter_counts(\"aab\")");
}

/// Case matters
#[test]
fn case_02() {
    assert_eq!(letter_counts("Aa"), HashMap::from([('A', 1), ('a', 1)]), "letter_counts(\"Aa\")");
}

/// Empty word
#[test]
fn case_03() {
    assert!(letter_counts("").is_empty(), "letter_counts(\"\") should be empty");
}
