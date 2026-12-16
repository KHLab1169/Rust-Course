//! Hidden tests for exercise A11.2a, "A file statistics CLI".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Counts and sorts
#[test]
fn case_01() {
    assert_eq!(stats("bb\na\ncccc\n", 2), Stats { lines: 3, longest: vec!["cccc", "bb"] }, "stats of the lines bb, a and cccc with top 2");
}

/// None, and more than there are
#[test]
fn case_02() {
    assert_eq!(stats("a\nbb\n", 0), Stats { lines: 2, longest: vec![] }, "two lines with top 0");
    assert_eq!(stats("a\nbb", 9), Stats { lines: 2, longest: vec!["bb", "a"] }, "two lines with top 9");
    assert_eq!(stats("", 3), Stats { lines: 0, longest: vec![] }, "an empty text with top 3");
}

/// Characters, not bytes
#[test]
fn case_03() {
    assert_eq!(stats("éééé\nabcde\n", 1).longest, ["abcde"], "the longest of éééé (4 characters) and abcde (5 characters)");
}

/// Same length
#[test]
fn case_04() {
    assert_eq!(stats("one\ntwo\nthree\nsix\n", 4).longest, ["three", "one", "two", "six"], "lines of the same length should keep the order of the file");
}
