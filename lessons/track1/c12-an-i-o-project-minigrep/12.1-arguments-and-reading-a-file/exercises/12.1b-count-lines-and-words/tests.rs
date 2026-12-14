//! Hidden tests for exercise 12.1b, "Count lines and words".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// A short poem
#[test]
fn case_01() {
    assert_eq!(counts("I'm nobody! Who are you?\nAre you nobody, too?\n"), "2 lines, 9 words", "counts of two lines");
}

/// A blank line
#[test]
fn case_02() {
    assert_eq!(counts("one\n\ntwo"), "3 lines, 2 words", "counts with a blank line in the middle");
}

/// Empty
#[test]
fn case_03() {
    assert_eq!(counts(""), "0 lines, 0 words", "counts of an empty text");
}
