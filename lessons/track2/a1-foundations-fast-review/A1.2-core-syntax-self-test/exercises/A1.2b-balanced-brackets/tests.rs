//! Hidden tests for exercise A1.2b, "Balanced brackets".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Balanced
#[test]
fn case_01() {
    assert!(is_balanced("([]{})"), "is_balanced(\"([]{{}})\")");
    assert!(is_balanced("fn main() { let v = vec![1, (2 + 3)]; }"), "is_balanced on a line of Rust");
}

/// Wrong kind
#[test]
fn case_02() {
    assert!(!is_balanced("(]"), "is_balanced(\"(]\")");
    assert!(!is_balanced("([)]"), "is_balanced(\"([)]\")");
}

/// Left open
#[test]
fn case_03() {
    assert!(!is_balanced("(("), "is_balanced(\"((\")");
    assert!(!is_balanced("{[]"), "is_balanced(\"{{[]\")");
}

/// Closed too soon
#[test]
fn case_04() {
    assert!(!is_balanced(")("), "is_balanced(\")(\")");
}

/// No brackets
#[test]
fn case_05() {
    assert!(is_balanced("no brackets"), "is_balanced(\"no brackets\")");
    assert!(is_balanced(""), "is_balanced(\"\")");
}
