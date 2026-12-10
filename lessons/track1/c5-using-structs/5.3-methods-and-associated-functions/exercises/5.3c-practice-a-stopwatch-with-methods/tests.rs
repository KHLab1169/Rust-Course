//! Hidden tests for exercise 5.3c, "Practice: A stopwatch with methods".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Records laps
#[test]
fn case_01() {
    let mut w = Stopwatch::new();
    w.lap(900);
    w.lap(850);
    assert_eq!(w.laps(), 2);
    assert_eq!(w.total(), 1750, "total after 900 and 850");
}

/// Fastest lap
#[test]
fn case_02() {
    let mut w = Stopwatch::new();
    for ms in [900, 850, 870] { w.lap(ms); }
    assert_eq!(w.fastest(), 850, "fastest of 900, 850, 870");
}

/// Empty stopwatch
#[test]
fn case_03() {
    let w = Stopwatch::new();
    assert_eq!((w.total(), w.fastest(), w.laps()), (0, 0, 0));
}
