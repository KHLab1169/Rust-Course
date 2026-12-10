//! Hidden tests for exercise 10.1c, "Practice: Generic helpers".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Largest of numbers and chars
#[test]
fn case_01() {
    assert_eq!(largest(&[3, 9, 2]), Some(9));
    assert_eq!(largest(&['x', 'b']), Some('x'));
    assert_eq!(largest(&[1.5, -2.0]), Some(1.5));
}

/// Empty slice
#[test]
fn case_02() {
    let empty: &[i32] = &[];
    assert_eq!(largest(empty), None);
}

/// Swap
#[test]
fn case_03() {
    assert_eq!(Pair { a: 1, b: 2 }.swap(), Pair { a: 2, b: 1 });
    assert_eq!(Pair { a: "x", b: "y" }.swap(), Pair { a: "y", b: "x" });
}

/// Max of a pair
#[test]
fn case_04() {
    assert_eq!(Pair { a: 4, b: 7 }.max(), 7);
    assert_eq!(Pair { a: 'z', b: 'a' }.max(), 'z');
}
