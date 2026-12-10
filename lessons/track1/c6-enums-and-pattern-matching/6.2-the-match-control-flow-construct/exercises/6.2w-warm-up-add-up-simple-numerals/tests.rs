//! Hidden tests for exercise 6.2w, "Warm-up: Add up simple numerals".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Sixteen
#[test]
fn case_01() {
    assert_eq!(simple_roman("XVI"), 16, "simple_roman(\"XVI\")");
}

/// Every numeral once
#[test]
fn case_02() {
    assert_eq!(simple_roman("MDCLXVI"), 1666, "simple_roman(\"MDCLXVI\")");
}

/// Empty and repeated
#[test]
fn case_03() {
    assert_eq!(simple_roman(""), 0, "simple_roman(\"\")");
    assert_eq!(simple_roman("IIII"), 4, "simple_roman(\"IIII\")");
}

/// No subtraction yet
#[test]
fn case_04() {
    assert_eq!(simple_roman("IV"), 6, "simple_roman(\"IV\")");
    assert_eq!(simple_roman("X?"), 10, "simple_roman(\"X?\")");
}
