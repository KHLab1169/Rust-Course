//! Hidden tests for exercise 19.3b, "Flatten nested if lets".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Notifies an example.com address
#[test]
fn case_01() {
    assert_eq!(notice_for(1), Some("notifying noor@example.com".to_string()), "notice_for(1)");
}

/// Nobody else
#[test]
fn case_02() {
    assert_eq!(notice_for(2), None, "notice_for(2): the user has no email");
    assert_eq!(notice_for(3), None, "notice_for(3): the email isn't at example.com");
    assert_eq!(notice_for(4), None, "notice_for(4): there is no such user");
}

/// One chain
// forbid: [["^\\s{8,}if\\b", "an if inside another if (join the conditions with &&)"]]
