//! Hidden tests for exercise 13.2a, "Rewrite loops as chains".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Sum of odd squares
#[test]
fn case_01() {
    assert_eq!(sum_odd_squares(), 166650, "sum_odd_squares()");
}

/// Longest word
#[test]
fn case_02() {
    assert_eq!(longest_word("a bbb cc"), Some("bbb"), "longest_word(\"a bbb cc\")");
    assert_eq!(longest_word("one three  five"), Some("three"), "longest_word(\"one three  five\")");
    let tie = longest_word("ab cd");
    assert!(tie == Some("ab") || tie == Some("cd"), "longest_word(\"ab cd\") gave {tie:?}");
}

/// No words
#[test]
fn case_03() {
    assert_eq!(longest_word(""), None, "longest_word(\"\")");
    assert_eq!(longest_word("   "), None, "longest_word(\"   \")");
    assert!(word_lengths("").is_empty(), "word_lengths(\"\") should be empty");
}

/// Word lengths
#[test]
fn case_04() {
    assert_eq!(word_lengths("a bbb cc"), vec![1, 3, 2], "word_lengths(\"a bbb cc\")");
    assert_eq!(word_lengths("  two   spaces "), vec![3, 6], "word_lengths(\"  two   spaces \")");
}

/// Chains, not loops
// forbid: [["\\.push\\(", "a push loop (use map and collect)"], ["\\+=", "a running total (use sum())"], ["^\\s*for\\b", "a for loop"]]
