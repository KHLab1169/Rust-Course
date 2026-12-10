//! Hidden tests for exercise 5.3x, "Weekly challenge: Rectangles with methods".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Area and perimeter
#[test]
fn case_01() {
    let r = Rect { width: 3, height: 4 };
    assert_eq!(r.area(), 12, "area of 3 x 4");
    assert_eq!(r.perimeter(), 14, "perimeter of 3 x 4");
}

/// A square
#[test]
fn case_02() {
    let s = Rect::square(5);
    assert_eq!((s.width, s.height), (5, 5), "Rect::square(5)");
}

/// can_hold
#[test]
fn case_03() {
    assert!(Rect::square(5).can_hold(&Rect { width: 4, height: 2 }), "5x5 holds 4x2");
    assert!(!Rect { width: 4, height: 2 }.can_hold(&Rect::square(5)), "4x2 does not hold 5x5");
}

/// Same size
#[test]
fn case_04() {
    assert!(!Rect::square(3).can_hold(&Rect::square(3)), "a rectangle can't hold one of the same size");
}
