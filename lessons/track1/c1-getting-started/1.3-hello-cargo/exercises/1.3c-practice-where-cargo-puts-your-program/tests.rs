//! Hidden tests for exercise 1.3c, "Practice: Where Cargo puts your program".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Debug build
#[test]
fn case_01() {
    assert_eq!(binary_path("hello", "debug"), "target/debug/hello", "binary_path(\"hello\", \"debug\")");
}

/// Release build
#[test]
fn case_02() {
    assert_eq!(binary_path("hello", "release"), "target/release/hello", "binary_path(\"hello\", \"release\")");
}

/// Another name
#[test]
fn case_03() {
    assert_eq!(binary_path("guessing_game", "release"), "target/release/guessing_game", "binary_path(\"guessing_game\", \"release\")");
}
