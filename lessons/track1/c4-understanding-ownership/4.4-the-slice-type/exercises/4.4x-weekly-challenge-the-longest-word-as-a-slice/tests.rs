//! Hidden tests for exercise 4.4x, "Weekly challenge: The longest word, as a slice".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// A sentence
#[test]
fn case_01() {
    assert_eq!(longest_word("the quick brown fox"), "quick", "longest_word(\"the quick brown fox\")");
}

/// One word
#[test]
fn case_02() {
    assert_eq!(longest_word("hi"), "hi", "longest_word(\"hi\")");
}

/// Longest at the end
#[test]
fn case_03() {
    assert_eq!(longest_word("a bb ccc"), "ccc", "longest_word(\"a bb ccc\")");
}

/// Ties keep the first
#[test]
fn case_04() {
    assert_eq!(longest_word("abc xyz ab"), "abc", "longest_word(\"abc xyz ab\")");
}

/// Empty
#[test]
fn case_05() {
    assert_eq!(longest_word(""), "", "longest_word(\"\")");
}
