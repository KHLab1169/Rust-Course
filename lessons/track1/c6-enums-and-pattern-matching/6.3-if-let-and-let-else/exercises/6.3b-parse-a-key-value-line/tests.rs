//! Hidden tests for exercise 6.3b, "Parse a key=value line".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// A key and a number
#[test]
fn case_01() {
    assert_eq!(parse_line("timeout=30"), Some((String::from("timeout"), 30)), "parse_line(\"timeout=30\")");
    assert_eq!(parse_line("level=-2"), Some((String::from("level"), -2)), "parse_line(\"level=-2\")");
}

/// Spaces are ignored
#[test]
fn case_02() {
    assert_eq!(parse_line("timeout = 30"), Some((String::from("timeout"), 30)), "parse_line(\"timeout = 30\")");
}

/// No equals sign
#[test]
fn case_03() {
    assert_eq!(parse_line("no equals sign"), None, "parse_line(\"no equals sign\")");
}

/// Not a number
#[test]
fn case_04() {
    assert_eq!(parse_line("retries=many"), None, "parse_line(\"retries=many\")");
}
