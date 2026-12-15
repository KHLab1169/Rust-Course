//! Hidden tests for exercise 12.3a, "Count matches".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Matching lines
#[test]
fn case_01() {
    let text = "a cat\na dog\nanother cat";
    assert_eq!(count("cat", text), 2, "count of cat");
    assert_eq!(count("dog", text), 1, "count of dog");
}

/// No match
#[test]
fn case_02() {
    assert_eq!(count("bird", "a cat\na dog"), 0, "count of bird");
    assert_eq!(count("cat", ""), 0, "count in an empty text");
}

/// Twice on one line
#[test]
fn case_03() {
    assert_eq!(count("cat", "cat and cat"), 1, "a line with cat twice counts once");
}

/// Case-sensitive
#[test]
fn case_04() {
    assert_eq!(count("Cat", "a cat"), 0, "count of Cat in \"a cat\"");
}
