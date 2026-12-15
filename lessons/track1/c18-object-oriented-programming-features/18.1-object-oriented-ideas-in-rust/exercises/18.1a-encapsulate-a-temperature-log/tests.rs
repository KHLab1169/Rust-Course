//! Hidden tests for exercise 18.1a, "Encapsulate a temperature log".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// An empty log
#[test]
fn case_01() {
    let log = TempLog::new();
    assert_eq!(log.len(), 0, "len of a new log");
    assert!(log.is_empty(), "is_empty of a new log");
    assert_eq!(log.min(), None, "min of a new log");
    assert_eq!(log.max(), None, "max of a new log");
}

/// Three readings
#[test]
fn case_02() {
    let mut log = TempLog::new();
    for t in [21.0, -4.5, 30.2] {
        log.add(t);
    }
    assert_eq!(log.len(), 3, "len after 21.0, -4.5, 30.2");
    assert!(!log.is_empty(), "is_empty after three readings");
    assert_eq!(log.min(), Some(-4.5), "min after 21.0, -4.5, 30.2");
    assert_eq!(log.max(), Some(30.2), "max after 21.0, -4.5, 30.2");
}

/// Warm readings only
#[test]
fn case_03() {
    let mut log = TempLog::new();
    for t in [18.5, 25.0, 19.0] {
        log.add(t);
    }
    assert_eq!(log.min(), Some(18.5), "min after 18.5, 25.0, 19.0");
    assert_eq!(log.max(), Some(25.0), "max after 18.5, 25.0, 19.0");
}

/// One reading
#[test]
fn case_04() {
    let mut log = TempLog::new();
    log.add(-3.0);
    assert_eq!((log.min(), log.max()), (Some(-3.0), Some(-3.0)), "min and max after the single reading -3.0");
}
