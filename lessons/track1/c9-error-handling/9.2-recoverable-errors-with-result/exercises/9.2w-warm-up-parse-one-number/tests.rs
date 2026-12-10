//! Hidden tests for exercise 9.2w, "Warm-up: Parse one number".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// A number
#[test]
fn case_01() {
    assert_eq!(parse_line("12"), Ok(12), "parse_line(\"12\")");
}

/// Spaces and a minus sign
#[test]
fn case_02() {
    assert_eq!(parse_line(" -3 "), Ok(-3), "parse_line(\" -3 \")");
}

/// Not a number
#[test]
fn case_03() {
    assert_eq!(parse_line("five"), Err("'five' is not a number".to_string()), "parse_line(\"five\")");
}

/// Empty line
#[test]
fn case_04() {
    assert_eq!(parse_line(""), Err("'' is not a number".to_string()), "parse_line(\"\")");
}
