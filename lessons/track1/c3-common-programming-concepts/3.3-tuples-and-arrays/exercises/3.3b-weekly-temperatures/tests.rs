//! Hidden tests for exercise 3.3b, "Weekly temperatures".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// A mild week
#[test]
fn case_01() {
    let (high, low, avg) = summary([21.5, 19.0, 23.1, 18.4, 25.0, 22.2, 20.7]);
    assert_eq!(high, 25.0, "the highest");
    assert_eq!(low, 18.4, "the lowest");
    assert!((avg - 149.9 / 7.0).abs() < 1e-9, "the average was {avg}, expected about 21.414");
}

/// A week below freezing
#[test]
fn case_02() {
    let (high, low, avg) = summary([-5.0, -3.0, -8.0, -1.0, -4.0, -6.0, -2.0]);
    assert_eq!(high, -1.0, "the highest");
    assert_eq!(low, -8.0, "the lowest");
    assert!((avg - (-29.0 / 7.0)).abs() < 1e-9, "the average was {avg}, expected about -4.143");
}

/// The same every day
#[test]
fn case_03() {
    assert_eq!(summary([12.0; 7]), (12.0, 12.0, 12.0), "summary([12.0; 7])");
}
