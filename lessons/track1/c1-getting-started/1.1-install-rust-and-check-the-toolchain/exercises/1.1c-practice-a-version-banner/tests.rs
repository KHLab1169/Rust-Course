//! Hidden tests for exercise 1.1c, "Practice: A version banner".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Current version
#[test]
fn case_01() {
    assert_eq!(version_banner(1, 85, 0), "Rust 1.85.0", "version_banner(1, 85, 0)");
}

/// Two-digit patch
#[test]
fn case_02() {
    assert_eq!(version_banner(2, 0, 13), "Rust 2.0.13", "version_banner(2, 0, 13)");
}

/// All zeros
#[test]
fn case_03() {
    assert_eq!(version_banner(0, 0, 0), "Rust 0.0.0", "version_banner(0, 0, 0)");
}
