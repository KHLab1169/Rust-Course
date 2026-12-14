//! Hidden tests for exercise 4.2b, "Build a greeting".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Two names
#[test]
fn case_01() {
    assert_eq!(make_greeting(String::from("Ada")), "Hello, Ada!", "make_greeting(\"Ada\")");
    assert_eq!(make_greeting(String::from("Linus")), "Hello, Linus!", "make_greeting(\"Linus\")");
}

/// Empty name
#[test]
fn case_02() {
    assert_eq!(make_greeting(String::new()), "Hello, !", "make_greeting(\"\")");
}
