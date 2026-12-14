//! Hidden tests for exercise 4.3a, "Borrow instead of move".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Borrowed, then used again
#[test]
fn case_01() {
    let s = String::from("borrowing");
    assert_eq!(calculate_length(&s), 9, "calculate_length(&\"borrowing\")");
    assert_eq!(s, "borrowing", "the String after the call");
}

/// Spaces count
#[test]
fn case_02() {
    let s = String::from("  padded  ");
    assert_eq!(calculate_length(&s), 10, "calculate_length(&\"  padded  \")");
}

/// Empty
#[test]
fn case_03() {
    assert_eq!(calculate_length(&String::new()), 0, "calculate_length(&\"\")");
}
