//! Hidden tests for exercise A11.2b, "Exit codes and stderr".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Invalid entries, in order
#[test]
fn case_01() {
    assert_eq!(invalid_lines("a@b.com\nnope\nx@y\n\n"), vec!["nope", "x@y"], "invalid_lines of a@b.com, nope, x@y and a blank line");
}

/// Trimmed
#[test]
fn case_02() {
    assert!(invalid_lines("  a@b.com  \n\tc@d.org").is_empty(), "valid addresses with spaces around them");
    assert_eq!(invalid_lines("  bad  \n"), vec!["bad"], "an invalid entry is returned trimmed");
}

/// Blank lines skipped
#[test]
fn case_03() {
    assert!(invalid_lines("\n   \n\n").is_empty(), "a file of blank lines");
    assert!(invalid_lines("").is_empty(), "an empty file");
}

/// The dot comes after the @
#[test]
fn case_04() {
    assert_eq!(invalid_lines("first.last@host\nme@site.io"), vec!["first.last@host"], "a dot only before the @ isn't enough");
}
