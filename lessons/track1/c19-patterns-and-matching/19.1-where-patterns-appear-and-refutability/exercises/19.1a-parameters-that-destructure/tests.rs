//! Hidden tests for exercise 19.1a, "Parameters that destructure".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// Distance
#[test]
fn case_01() {
    assert!(close(distance(&(0.0, 0.0), &(3.0, 4.0)), 5.0), "distance from (0, 0) to (3, 4)");
    assert!(close(distance(&(-1.0, 2.0), &(2.0, -2.0)), 5.0), "distance from (-1, 2) to (2, -2)");
    assert!(close(distance(&(1.0, 1.0), &(1.0, 1.0)), 0.0), "distance from a point to itself");
}

/// A route
#[test]
fn case_02() {
    let route = [(0.0, 0.0), (3.0, 4.0), (6.0, 8.0)];
    assert!(close(route_length(&route), 10.0), "route_length of (0, 0), (3, 4), (6, 8)");
    let back = [(0.0, 0.0), (0.0, 2.0), (0.0, 0.0)];
    assert!(close(route_length(&back), 4.0), "route_length of (0, 0), (0, 2), (0, 0)");
}

/// Short routes
#[test]
fn case_03() {
    assert!(close(route_length(&[(5.0, 5.0)]), 0.0), "route_length of one point");
    assert!(close(route_length(&[]), 0.0), "route_length of no points");
}
