//! Hidden tests for exercise 7.3c, "Practice: Paths, use and re-exports".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Full paths
#[test]
fn case_01() {
    let lb = units::weight::kg_to_lb(10.0);
    assert!((lb - 22.0462).abs() < 1e-6, "kg_to_lb(10.0) gave {lb}");
    let mi = units::length::km_to_miles(5.0);
    assert!((mi - 3.106855).abs() < 1e-6, "km_to_miles(5.0) gave {mi}");
}

/// Re-export
#[test]
fn case_02() {
    assert_eq!(km_to_miles(5.0), units::length::km_to_miles(5.0));
}

/// Marathon
#[test]
fn case_03() {
    let m = marathon_miles();
    assert!((m - 26.2188).abs() < 0.001, "marathon_miles() gave {m}");
}
