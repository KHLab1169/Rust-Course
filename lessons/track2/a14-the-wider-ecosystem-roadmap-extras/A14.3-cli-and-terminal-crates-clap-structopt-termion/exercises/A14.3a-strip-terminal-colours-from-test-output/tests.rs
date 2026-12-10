//! Hidden tests for exercise A14.3a, "Strip terminal colours from test output".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Colours
#[test]
fn case_01() {
    assert_eq!(strip_ansi("\x1b[32mok\x1b[0m"), "ok");
    assert_eq!(strip_ansi("\x1b[1;31mFAILED\x1b[0m test"), "FAILED test");
}

/// Other sequences
#[test]
fn case_02() {
    assert_eq!(strip_ansi("50%\x1b[K done"), "50% done", "clear-line code");
    assert_eq!(strip_ansi("plain text"), "plain text");
}

/// Lone escape kept
#[test]
fn case_03() {
    assert_eq!(strip_ansi("a\x1bb"), "a\x1bb");
}

/// Visible width
#[test]
fn case_04() {
    assert_eq!(visible_width("\x1b[33mwarn\x1b[0m"), 4);
    assert_eq!(visible_width("\x1b[1mcafé\x1b[0m"), 4, "é is one character");
}
