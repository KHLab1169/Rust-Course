//! Hidden tests for exercise 7.2a, "A geometry module".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn area_is(r: f64, want: f64) {
    let got = geometry::circle_area(r);
    assert!((got - want).abs() < 1e-9, "geometry::circle_area({r:?}) returned {got}, expected about {want:.5}");
}

/// Circle areas
#[test]
fn case_01() {
    area_is(1.0, std::f64::consts::PI);
    area_is(2.0, 4.0 * std::f64::consts::PI);
    area_is(0.0, 0.0);
}
