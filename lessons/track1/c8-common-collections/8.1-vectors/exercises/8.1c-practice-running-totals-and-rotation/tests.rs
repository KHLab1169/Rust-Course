//! Hidden tests for exercise 8.1c, "Practice: Running totals and rotation".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Running total
#[test]
fn case_01() {
    assert_eq!(running_total(&[1, 2, 3, 4]), vec![1, 3, 6, 10]);
    assert_eq!(running_total(&[5, -5, 2]), vec![5, 0, 2]);
    assert!(running_total(&[]).is_empty());
}

/// Rotate
#[test]
fn case_02() {
    let mut v = vec![1, 2, 3, 4, 5];
    rotate_left(&mut v, 2);
    assert_eq!(v, vec![3, 4, 5, 1, 2]);
}

/// Rotate wraps around
#[test]
fn case_03() {
    let mut v = vec![1, 2, 3, 4, 5];
    rotate_left(&mut v, 7);
    assert_eq!(v, vec![3, 4, 5, 1, 2], "k = 7 on 5 elements is k = 2");
}

/// Rotate empty
#[test]
fn case_04() {
    let mut v: Vec<i32> = Vec::new();
    rotate_left(&mut v, 3);
    assert!(v.is_empty());
}
