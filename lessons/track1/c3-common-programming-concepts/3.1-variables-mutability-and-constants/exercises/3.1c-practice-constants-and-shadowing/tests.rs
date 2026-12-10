//! Hidden tests for exercise 3.1c, "Practice: Constants and shadowing".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Hours, minutes, seconds
#[test]
fn case_01() {
    assert_eq!(to_seconds(1, 2, 3), 3723, "to_seconds(1, 2, 3)");
    assert_eq!(to_seconds(0, 0, 0), 0, "to_seconds(0, 0, 0)");
}

/// Constants
#[test]
fn case_02() {
    assert_eq!(SECONDS_PER_HOUR, 3600);
    assert_eq!(SECONDS_PER_MINUTE, 60);
    assert_eq!(to_seconds(2, 0, 0), 2 * SECONDS_PER_HOUR);
}

/// Spaces around the text
#[test]
fn case_03() {
    assert_eq!(trimmed_len("  a b  c "), 6, "trimmed_len(\"  a b  c \")");
    assert_eq!(trimmed_len(" abc "), 3, "trimmed_len(\" abc \")");
    assert_eq!(trimmed_len("   "), 0, "trimmed_len(\"   \")");
}
