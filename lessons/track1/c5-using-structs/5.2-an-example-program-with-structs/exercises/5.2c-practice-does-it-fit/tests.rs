//! Hidden tests for exercise 5.2c, "Practice: Does it fit?".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Area
#[test]
fn case_01() {
    assert_eq!(area(&Rect { width: 3, height: 4 }), 12);
}

/// Fits as it is
#[test]
fn case_02() {
    assert!(fits_inside(&Rect { width: 2, height: 3 }, &Rect { width: 4, height: 4 }));
}

/// Fits when turned
#[test]
fn case_03() {
    assert!(fits_inside(&Rect { width: 2, height: 5 }, &Rect { width: 6, height: 3 }), "2x5 fits in 6x3 when turned");
}

/// Edges and misses
#[test]
fn case_04() {
    assert!(fits_inside(&Rect { width: 4, height: 4 }, &Rect { width: 4, height: 4 }), "Equal rectangles fit");
    assert!(fits_inside(&Rect { width: 4, height: 2 }, &Rect { width: 4, height: 3 }), "4x2 fits in 4x3, touching the sides");
    assert!(!fits_inside(&Rect { width: 5, height: 1 }, &Rect { width: 4, height: 4 }), "5x1 does not fit in 4x4");
    assert!(!fits_inside(&Rect { width: 7, height: 7 }, &Rect { width: 6, height: 9 }));
}
