//! Hidden tests for exercise 15.4c, "Practice: A mock with RefCell".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Records a warning
#[test]
fn case_01() {
    let mock = MockMessenger::new();
    let mut t = LimitTracker::new(&mock, 100);
    t.set_value(80);
    let sent = mock.sent_messages();
    assert_eq!(sent.len(), 1, "one message expected, got {sent:?}");
    assert!(sent[0].contains("75%"));
}

/// Several messages
#[test]
fn case_02() {
    let mock = MockMessenger::new();
    let mut t = LimitTracker::new(&mock, 100);
    t.set_value(50);
    t.set_value(95);
    t.set_value(100);
    let sent = mock.sent_messages();
    assert_eq!(sent.len(), 2, "50 sends nothing; got {sent:?}");
    assert!(sent[0].contains("90%") && sent[1].starts_with("Error"));
}
