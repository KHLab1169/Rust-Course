//! Hidden tests for exercise A13.4a, "Wait for a condition instead of sleeping".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Becomes true
#[test]
fn case_01() {
    let clock = FakeClock::default();
    let mut calls = 0;
    let r = wait_until(&clock, 1000, 100, || { calls += 1; calls == 3 });
    assert_eq!(r, Ok(3));
    assert_eq!(clock.now_ms(), 200, "two sleeps of 100 ms");
}

/// Already true
#[test]
fn case_02() {
    let clock = FakeClock::default();
    assert_eq!(wait_until(&clock, 1000, 100, || true), Ok(1));
    assert_eq!(clock.now_ms(), 0, "no sleep when the condition is already true");
}

/// Times out
#[test]
fn case_03() {
    let clock = FakeClock::default();
    assert_eq!(wait_until(&clock, 1000, 300, || false), Err(Timeout { waited_ms: 900, attempts: 4 }));
}

/// Never sleeps past the timeout
#[test]
fn case_04() {
    let clock = FakeClock::default();
    clock.now.set(5000);
    let _ = wait_until(&clock, 250, 100, || false);
    assert!(clock.now_ms() - 5000 <= 250, "slept {} ms with a 250 ms timeout", clock.now_ms() - 5000);
    assert_eq!(clock.now_ms(), 5200);
}
