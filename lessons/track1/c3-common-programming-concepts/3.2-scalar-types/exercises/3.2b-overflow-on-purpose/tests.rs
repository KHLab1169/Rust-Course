//! Hidden tests for exercise 3.2b, "Overflow on purpose".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Saturating stops at 255
#[test]
fn case_01() {
    assert_eq!(saturating(200, 100), 255, "saturating(200, 100)");
    assert_eq!(saturating(255, 255), 255, "saturating(255, 255)");
}

/// Wrapping starts again from 0
#[test]
fn case_02() {
    assert_eq!(wrapping(200, 100), 44, "wrapping(200, 100)");
    assert_eq!(wrapping(255, 1), 0, "wrapping(255, 1)");
}

/// When the sum fits
#[test]
fn case_03() {
    assert_eq!(saturating(200, 50), 250, "saturating(200, 50)");
    assert_eq!(wrapping(200, 50), 250, "wrapping(200, 50)");
    assert_eq!(saturating(0, 0), 0, "saturating(0, 0)");
}
