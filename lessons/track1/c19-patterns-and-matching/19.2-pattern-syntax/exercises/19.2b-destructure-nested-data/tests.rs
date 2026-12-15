//! Hidden tests for exercise 19.2b, "Destructure nested data".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Circles
#[test]
fn case_01() {
    assert!(touches_origin(&Shape::Circle { center: (0, 0), r: 3 }), "a circle centred at (0, 0)");
    assert!(!touches_origin(&Shape::Circle { center: (0, 1), r: 1 }), "a circle centred at (0, 1)");
    assert!(!touches_origin(&Shape::Circle { center: (1, 1), r: 10 }), "a big circle centred at (1, 1)");
}

/// Lines
#[test]
fn case_02() {
    assert!(touches_origin(&Shape::Line((0, 0), (9, 9))), "a line starting at (0, 0)");
    assert!(touches_origin(&Shape::Line((5, 5), (0, 0))), "a line ending at (0, 0)");
    assert!(!touches_origin(&Shape::Line((0, 1), (1, 0))), "a line with no end at (0, 0)");
}
