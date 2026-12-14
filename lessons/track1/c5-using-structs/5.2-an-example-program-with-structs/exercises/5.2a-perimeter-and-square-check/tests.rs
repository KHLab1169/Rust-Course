//! Hidden tests for exercise 5.2a, "Perimeter and square check".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Perimeter
#[test]
fn case_01() {
    assert_eq!(perimeter(&Rectangle { width: 3, height: 7 }), 20, "perimeter of 3 by 7");
    assert_eq!(perimeter(&Rectangle { width: 10, height: 10 }), 40, "perimeter of 10 by 10");
}

/// Square or not
#[test]
fn case_02() {
    assert!(is_square(&Rectangle { width: 10, height: 10 }), "a 10 by 10 rectangle is a square");
    assert!(!is_square(&Rectangle { width: 3, height: 7 }), "a 3 by 7 rectangle isn't a square");
    assert!(!is_square(&Rectangle { width: 7, height: 3 }), "a 7 by 3 rectangle isn't a square");
}

/// Zero by zero
#[test]
fn case_03() {
    assert_eq!(perimeter(&Rectangle { width: 0, height: 0 }), 0, "perimeter of 0 by 0");
    assert!(is_square(&Rectangle { width: 0, height: 0 }), "a 0 by 0 rectangle is a square");
}
