//! Hidden tests for exercise 13.3r, "Refactor: Turn the loops into iterator chains".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Evens squared
#[test]
fn case_01() {
    assert_eq!(evens_squared(&[1, 2, 3, 4, -2]), vec![4, 16, 4]);
    assert!(evens_squared(&[]).is_empty());
}

/// Total length
#[test]
fn case_02() {
    assert_eq!(total_len(&["ab", "cde", ""]), 5);
}

/// Count long
#[test]
fn case_03() {
    assert_eq!(count_long(&["a", "abcd", "abc"], 3), 2);
    assert_eq!(count_long(&[], 1), 0);
}

/// Cleaned up
// forbid: [["\\.push\\(", "a push loop (use filter, map and collect)"], ["\\+=", "a running total or counter (use sum() or count())"], ["^\\s*for\\b", "a for loop"]]
