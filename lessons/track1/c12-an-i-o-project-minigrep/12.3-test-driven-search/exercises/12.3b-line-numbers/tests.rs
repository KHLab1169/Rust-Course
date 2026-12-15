//! Hidden tests for exercise 12.3b, "Line numbers".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Numbered from one
#[test]
fn case_01() {
    assert_eq!(search_numbered("two", "one\ntwo\nthree two"), vec![(2, "two"), (3, "three two")], "search_numbered(\"two\", ...)");
}

/// Numbers can skip
#[test]
fn case_02() {
    assert_eq!(search_numbered("x", "x\na\nb\nx"), vec![(1, "x"), (4, "x")], "matches on lines 1 and 4");
}

/// No match
#[test]
fn case_03() {
    assert!(search_numbered("z", "one\ntwo").is_empty(), "no line contains z");
}
