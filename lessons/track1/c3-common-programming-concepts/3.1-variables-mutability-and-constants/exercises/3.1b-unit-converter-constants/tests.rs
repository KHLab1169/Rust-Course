//! Hidden tests for exercise 3.1b, "Unit converter constants".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn close(got: f64, want: f64) -> bool {
    (got - want).abs() < 1e-9
}

/// The constants
#[test]
fn case_01() {
    assert!(close(CM_PER_INCH, 2.54), "CM_PER_INCH is {CM_PER_INCH}, expected 2.54");
    assert!(close(METRES_PER_MILE, 1609.344), "METRES_PER_MILE is {METRES_PER_MILE}, expected 1609.344");
}

/// Inches to centimetres
#[test]
fn case_02() {
    let got = inches_to_cm(12.0);
    assert!(close(got, 30.48), "inches_to_cm(12.0) returned {got}, expected 30.48");
    let got = inches_to_cm(0.0);
    assert!(close(got, 0.0), "inches_to_cm(0.0) returned {got}, expected 0.0");
}

/// Miles to metres
#[test]
fn case_03() {
    let got = miles_to_metres(26.2);
    assert!((got - 42164.8128).abs() < 1e-6, "miles_to_metres(26.2) returned {got}, expected about 42164.8");
    let got = miles_to_metres(1.0);
    assert!(close(got, 1609.344), "miles_to_metres(1.0) returned {got}, expected 1609.344");
}
