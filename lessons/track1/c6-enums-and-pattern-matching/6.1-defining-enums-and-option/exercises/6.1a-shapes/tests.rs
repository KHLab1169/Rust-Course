//! Hidden tests for exercise 6.1a, "Shapes".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn area_is(s: Shape, want: f64, what: &str) {
    let got = s.area();
    assert!((got - want).abs() < 1e-9, "the area of {what} was {got}, expected {want}");
}

/// Rectangle
#[test]
fn case_01() {
    area_is(Shape::Rectangle(2.0, 3.0), 6.0, "a 2 by 3 rectangle");
}

/// Triangle
#[test]
fn case_02() {
    area_is(Shape::Triangle(4.0, 5.0), 10.0, "a triangle with base 4 and height 5");
}

/// Circle
#[test]
fn case_03() {
    area_is(Shape::Circle(1.0), std::f64::consts::PI, "a circle of radius 1");
    area_is(Shape::Circle(2.0), 4.0 * std::f64::consts::PI, "a circle of radius 2");
    area_is(Shape::Circle(0.0), 0.0, "a circle of radius 0");
}
