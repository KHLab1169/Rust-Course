//! Hidden tests for exercise 4.2c, "Practice: Take it and give it back".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Adds the signature
#[test]
fn case_01() {
    assert_eq!(add_signature("Hi".to_string(), "Ada"), "Hi\n-- Ada", "add_signature(\"Hi\", \"Ada\")");
}

/// Empty text
#[test]
fn case_02() {
    assert_eq!(add_signature(String::new(), "Ben"), "\n-- Ben", "add_signature(\"\", \"Ben\")");
}

/// Reuses the String
#[test]
fn case_03() {
    let mut s = String::with_capacity(100);
    s.push_str("Hello");
    let ptr = s.as_ptr();
    let out = add_signature(s, "Cy");
    assert_eq!(out.as_ptr(), ptr, "Return the String you were given (push onto it) instead of building a new one");
}
