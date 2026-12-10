//! Hidden tests for exercise 6.3x, "Weekly challenge: Shapes and maybe-shapes".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Areas
#[test]
fn case_01() {
    assert_eq!(area(&Shape::Rect(3.0, 4.0)), 12.0, "Rect(3, 4)");
    assert_eq!(area(&Shape::Square(2.5)), 6.25, "Square(2.5)");
    assert!((area(&Shape::Circle(2.0)) - 4.0 * std::f64::consts::PI).abs() < 1e-9, "Circle(2)");
}

/// describe Some
#[test]
fn case_02() {
    assert_eq!(describe(Some(&Shape::Circle(1.0))), "area 3.1", "describe(Some(Circle(1)))");
    assert_eq!(describe(Some(&Shape::Rect(3.0, 4.0))), "area 12.0", "describe(Some(Rect(3, 4)))");
}

/// describe None
#[test]
fn case_03() {
    assert_eq!(describe(None), "no shape", "describe(None)");
}
