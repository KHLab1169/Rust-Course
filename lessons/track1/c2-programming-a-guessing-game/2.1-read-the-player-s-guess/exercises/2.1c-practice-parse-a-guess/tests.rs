//! Hidden tests for exercise 2.1c, "Practice: Parse a guess".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// A guess with a newline
#[test]
fn case_01() {
    assert_eq!(parse_guess("42\n"), 42, "parse_guess(\"42\\n\")");
}

/// Spaces around it
#[test]
fn case_02() {
    assert_eq!(parse_guess("  7 "), 7, "parse_guess(\"  7 \")");
    assert_eq!(parse_guess("0"), 0, "parse_guess(\"0\")");
}

/// Not a number stops the program
#[test]
#[should_panic(expected = "Please type a number!")]
fn case_03() {
    parse_guess("abc");
}
