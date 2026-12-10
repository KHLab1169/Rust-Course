//! Hidden tests for exercise A14.7a, "A driver tested against a mock pin".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Starts low
#[test]
fn case_01() {
    let b = Blinker::new(MockPin::default());
    assert!(!b.is_lit());
    assert_eq!(b.release().log, vec!["low"]);
}

/// Toggle
#[test]
fn case_02() {
    let mut b = Blinker::new(MockPin::default());
    b.toggle();
    assert!(b.is_lit());
    b.toggle();
    assert_eq!(b.release().log, vec!["low", "high", "low"]);
}

/// Blink
#[test]
fn case_03() {
    let mut b = Blinker::new(MockPin::default());
    b.blink(2);
    assert!(!b.is_lit(), "blink ends where it started");
    assert_eq!(b.release().log, vec!["low", "high", "low", "high", "low"]);
    let mut z = Blinker::new(MockPin::default());
    z.blink(0);
    assert_eq!(z.release().log, vec!["low"]);
}
