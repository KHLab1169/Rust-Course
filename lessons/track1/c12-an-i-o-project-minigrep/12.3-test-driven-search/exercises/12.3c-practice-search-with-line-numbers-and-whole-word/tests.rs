//! Hidden tests for exercise 12.3c, "Practice: Search with line numbers and whole words".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Whole words only
#[test]
fn case_01() {
    assert_eq!(search_words("to", "to be\nor not to be\ntoday"), vec![(1, "to be"), (2, "or not to be")]);
}

/// Punctuation
#[test]
fn case_02() {
    assert_eq!(search_words("to", "(to)\ntoto"), vec![(1, "(to)")]);
}

/// A later match counts
#[test]
fn case_03() {
    assert_eq!(search_words("cat", "concat cat"), vec![(1, "concat cat")], "The first match is inside a word but the second is whole");
}

/// Case and no matches
#[test]
fn case_04() {
    assert!(search_words("To", "to be").is_empty());
    assert!(search_words("x", "").is_empty());
}
