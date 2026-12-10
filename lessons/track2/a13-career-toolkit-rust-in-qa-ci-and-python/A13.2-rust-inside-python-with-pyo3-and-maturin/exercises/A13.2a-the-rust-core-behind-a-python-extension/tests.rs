//! Hidden tests for exercise A13.2a, "The Rust core behind a Python extension".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Classic example
#[test]
fn case_01() {
    assert_eq!(edit_distance("kitten", "sitting"), 3);
    assert_eq!(edit_distance("flaw", "lawn"), 2);
}

/// Empty and equal
#[test]
fn case_02() {
    assert_eq!(edit_distance("", "abc"), 3);
    assert_eq!(edit_distance("abc", ""), 3);
    assert_eq!(edit_distance("same", "same"), 0);
}

/// Characters, not bytes
#[test]
fn case_03() {
    assert_eq!(edit_distance("café", "cafe"), 1, "é is one character");
}

/// Closest name
#[test]
fn case_04() {
    assert_eq!(closest("test_login", &["test_logout", "test_login_ok", "test_signup"]), Some("test_logout"));
    assert_eq!(closest("ab", &["ax", "ay"]), Some("ax"), "first on ties");
    assert_eq!(closest("x", &[]), None);
}
