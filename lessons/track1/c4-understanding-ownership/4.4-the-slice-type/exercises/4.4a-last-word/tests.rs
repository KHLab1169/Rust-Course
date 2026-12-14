//! Hidden tests for exercise 4.4a, "Last word".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// A sentence
#[test]
fn case_01() {
    assert_eq!(last_word("the quick brown fox"), "fox", "last_word(\"the quick brown fox\")");
    assert_eq!(last_word("two words"), "words", "last_word(\"two words\")");
}

/// One word
#[test]
fn case_02() {
    assert_eq!(last_word("rust"), "rust", "last_word(\"rust\")");
}

/// Empty
#[test]
fn case_03() {
    assert_eq!(last_word(""), "", "last_word(\"\")");
}
