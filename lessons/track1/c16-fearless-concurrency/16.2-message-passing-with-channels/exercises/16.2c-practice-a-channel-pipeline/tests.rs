//! Hidden tests for exercise 16.2c, "Practice: A channel pipeline".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Counts all words
#[test]
fn case_01() {
    let lines = vec!["a b".to_string(), "c d e".to_string(), "f".to_string()];
    assert_eq!(count_words_parallel(lines, 2), 6);
}

/// More workers than lines
#[test]
fn case_02() {
    let lines = vec!["one two".to_string()];
    assert_eq!(count_words_parallel(lines, 5), 2);
}

/// Many lines
#[test]
fn case_03() {
    let lines: Vec<String> = (0..100).map(|i| format!("w{i} x")).collect();
    assert_eq!(count_words_parallel(lines, 3), 200);
    assert_eq!(count_words_parallel(Vec::new(), 3), 0);
}
