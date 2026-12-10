//! Hidden tests for exercise 8.3c, "Practice: Word frequencies".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Counts
#[test]
fn case_01() {
    let c = word_counts("The cat. the CAT, the dog!");
    assert_eq!(c.get("the"), Some(&3));
    assert_eq!(c.get("cat"), Some(&2));
    assert_eq!(c.get("dog"), Some(&1));
    assert_eq!(c.len(), 3, "word_counts gave {c:?}");
}

/// Punctuation only
#[test]
fn case_02() {
    assert!(word_counts("-- !!").is_empty());
}

/// Top word
#[test]
fn case_03() {
    assert_eq!(top_word("the cat the"), Some("the".to_string()));
}

/// Ties and empty
#[test]
fn case_04() {
    assert_eq!(top_word("b a b a"), Some("a".to_string()), "Ties go to the alphabetically first word");
    assert_eq!(top_word(""), None);
}
