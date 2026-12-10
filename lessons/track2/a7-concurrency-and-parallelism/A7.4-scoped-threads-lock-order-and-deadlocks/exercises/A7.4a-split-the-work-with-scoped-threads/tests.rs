//! Hidden tests for exercise A7.4a, "Split the work with scoped threads".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Sums match a plain sum
#[test]
fn case_01() {
    assert_eq!(parallel_sum(&[1, 2, 3, 4, 5], 2), 15);
    let big: Vec<u64> = (1..=10_000).collect();
    for t in [1, 2, 3, 4, 7, 16] {
        assert_eq!(parallel_sum(&big, t), 50_005_000, "with {t} threads");
    }
}

/// Edge cases: no data, 0 threads, more threads than items
#[test]
fn case_02() {
    assert_eq!(parallel_sum(&[], 4), 0, "an empty slice sums to 0");
    assert_eq!(parallel_sum(&[5, 6], 0), 11, "0 threads counts as 1");
    assert_eq!(parallel_sum(&[5, 6], 10), 11, "more threads than items");
}

/// Counting words across documents
#[test]
fn case_03() {
    let docs = ["Hello, world!", "hello again", "World... HELLO?"];
    let counts = word_counts(&docs, 2);
    assert_eq!(counts.get("hello"), Some(&3), "case is ignored");
    assert_eq!(counts.get("world"), Some(&2), "punctuation is trimmed");
    assert_eq!(counts.get("again"), Some(&1));
    assert_eq!(counts.len(), 3);
}

/// The thread count does not change the answer
#[test]
fn case_04() {
    let docs: Vec<String> = (0..50).map(|i| format!("alpha beta{} gamma, alpha!", i % 5)).collect();
    let refs: Vec<&str> = docs.iter().map(|s| s.as_str()).collect();
    let one = word_counts(&refs, 1);
    assert_eq!(one.get("alpha"), Some(&100));
    assert_eq!(one.get("beta3"), Some(&10));
    for t in [0, 2, 3, 8, 100] {
        assert_eq!(word_counts(&refs, t), one, "with {t} threads");
    }
    assert!(word_counts(&[], 3).is_empty());
    assert!(word_counts(&["  ...  !!"], 2).is_empty(), "pieces that are only punctuation are skipped");
}

/// Both functions use thread::scope
#[test]
fn case_05() {
    let src = include_str!("exercise.rs");
    let mine = src.split("mod grader_tests").next().unwrap_or("");
    assert!(mine.matches("scope(").count() >= 2, "use std::thread::scope in parallel_sum and in word_counts");
}
