//! Hidden tests for exercise A5.3b, "Fixed-size vectors with const generics".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Adding
#[test]
fn case_01() {
    assert_eq!(Vector([1.0, 2.0]) + Vector([3.0, 4.0]), Vector([4.0, 6.0]), "Vector([1, 2]) + Vector([3, 4])");
    assert_eq!(Vector([1.0, 2.0, 3.0]) + Vector([-1.0, 0.5, 0.0]), Vector([0.0, 2.5, 3.0]), "adding two 3D vectors");
}

/// Dot products
#[test]
fn case_02() {
    assert_eq!(Vector([1.0, 2.0, 3.0]).dot(&Vector([4.0, 5.0, 6.0])), 32.0, "[1, 2, 3] dot [4, 5, 6]");
    assert_eq!(Vector([1.0, 0.0]).dot(&Vector([0.0, 1.0])), 0.0, "perpendicular vectors");
}

/// No elements
#[test]
fn case_03() {
    let e: Vector<0> = Vector([]);
    assert_eq!(e.dot(&e), 0.0, "the dot product of two Vector<0>");
    assert_eq!(e + e, Vector([]), "adding two Vector<0>");
}
