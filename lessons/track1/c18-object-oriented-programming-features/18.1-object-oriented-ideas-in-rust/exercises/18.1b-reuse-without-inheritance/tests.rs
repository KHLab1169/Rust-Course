//! Hidden tests for exercise 18.1b, "Reuse without inheritance".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Areas
#[test]
fn case_01() {
    assert!((Circle(1.0).area() - std::f64::consts::PI).abs() < 1e-9, "Circle(1.0).area()");
    assert!((Square(2.0).area() - 4.0).abs() < 1e-9, "Square(2.0).area()");
    assert!((Hexagon(2.0).area() - 6.0 * 3f64.sqrt()).abs() < 1e-9, "Hexagon(2.0).area()");
}

/// Describe
#[test]
fn case_02() {
    assert_eq!(Circle(1.0).describe(), "circle with area 3.14", "Circle(1.0).describe()");
    assert_eq!(Square(2.0).describe(), "square with area 4.00", "Square(2.0).describe()");
    assert_eq!(Hexagon(1.0).describe(), "hexagon with area 2.60", "Hexagon(1.0).describe()");
}

/// A new shape gets describe for free
#[test]
fn case_03() {
    struct Strip;
    impl Shape for Strip {
        fn name(&self) -> String {
            "strip".into()
        }
        fn area(&self) -> f64 {
            0.5
        }
    }
    assert_eq!(Strip.describe(), "strip with area 0.50", "describe on a type that implements only name and area");
}
