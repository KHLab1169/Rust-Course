//! Hidden tests for exercise 10.3a, "First of two".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// The first one
#[test]
fn case_01() {
    assert_eq!(first_nonempty("first", "second"), "first", "first_nonempty(\"first\", \"second\")");
}

/// The first is empty
#[test]
fn case_02() {
    assert_eq!(first_nonempty("", "second"), "second", "first_nonempty(\"\", \"second\")");
}

/// Both empty
#[test]
fn case_03() {
    assert_eq!(first_nonempty("", ""), "", "first_nonempty(\"\", \"\")");
}
