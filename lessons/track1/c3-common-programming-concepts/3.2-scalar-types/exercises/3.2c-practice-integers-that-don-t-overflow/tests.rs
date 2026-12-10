//! Hidden tests for exercise 3.2c, "Practice: Integers that don't overflow".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Average without overflow
#[test]
fn case_01() {
    assert_eq!(average_u8(200, 100), 150, "average_u8(200, 100)");
    assert_eq!(average_u8(255, 255), 255, "average_u8(255, 255)");
}

/// Rounds down
#[test]
fn case_02() {
    assert_eq!(average_u8(0, 1), 0, "average_u8(0, 1)");
    assert_eq!(average_u8(3, 4), 3, "average_u8(3, 4)");
}

/// Percentages
#[test]
fn case_03() {
    assert_eq!(percent_of(1, 4), 25.0, "percent_of(1, 4)");
    assert_eq!(percent_of(5, 5), 100.0, "percent_of(5, 5)");
}

/// Zero whole
#[test]
fn case_04() {
    assert_eq!(percent_of(3, 0), 0.0, "percent_of(3, 0)");
}
