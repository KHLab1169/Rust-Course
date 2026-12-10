//! Hidden tests for exercise A13.5a, "Interview kata: balanced brackets".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Balanced
#[test]
fn case_01() {
    assert!(is_balanced("fn main() { let v = [1, 2]; }"));
    assert!(is_balanced(""));
    assert!(is_balanced("{[()()]}"));
}

/// Wrong kind
#[test]
fn case_02() {
    assert!(!is_balanced("(]"));
    assert_eq!(first_error("(]"), Some(1));
    assert_eq!(first_error("{[}]"), Some(2));
}

/// Nothing to close
#[test]
fn case_03() {
    assert_eq!(first_error(")("), Some(0));
    assert_eq!(first_error("ab)"), Some(2));
}

/// Left open
#[test]
fn case_04() {
    assert_eq!(first_error("(("), Some(2));
    assert_eq!(first_error("é(x"), Some(3), "counts characters, not bytes");
    assert_eq!(first_error("[ok]"), None);
}
