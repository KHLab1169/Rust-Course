//! Hidden tests for exercise 8.3r, "Refactor: Tidy the word helpers".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Lengths
#[test]
fn case_01() {
    let m = word_lengths(&["hi", "rust"]);
    assert_eq!(m.get("rust"), Some(&4));
    assert_eq!(m.len(), 2);
}

/// Shouting
#[test]
fn case_02() {
    assert_eq!(shout_all(&["hi", "you"]), vec!["HI!", "YOU!"]);
    assert!(shout_all(&[]).is_empty());
}

/// Cleaned up
// forbid: [["\\bfor\\s+[^{]+?\\s+in\\s+\\w+\\.iter\\(\\)", "a for loop over words.iter() (write for w in words)"], ["String::from\\(\"\"\\)", "String::from(\"\") (write String::new())"]]
