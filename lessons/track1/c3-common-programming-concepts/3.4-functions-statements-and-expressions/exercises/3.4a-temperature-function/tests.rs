//! Hidden tests for exercise 3.4a, "Temperature function".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn check(c: f64, want: f64) {
    let got = celsius_to_fahrenheit(c);
    assert!((got - want).abs() < 1e-9, "celsius_to_fahrenheit({c:?}) returned {got}, expected {want:?}");
}

/// Freezing and boiling
#[test]
fn case_01() {
    check(0.0, 32.0);
    check(100.0, 212.0);
}

/// Body temperature
#[test]
fn case_02() {
    check(37.0, 98.6);
}

/// The same on both scales
#[test]
fn case_03() {
    check(-40.0, -40.0);
}
