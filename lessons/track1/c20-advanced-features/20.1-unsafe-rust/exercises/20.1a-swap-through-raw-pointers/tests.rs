//! Hidden tests for exercise 20.1a, "Swap through raw pointers".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Four elements
#[test]
fn case_01() {
    let mut v = [1, 2, 3, 4];
    swap_ends(&mut v);
    assert_eq!(v, [4, 2, 3, 1], "swap_ends on [1, 2, 3, 4]");
}

/// Two elements
#[test]
fn case_02() {
    let mut v = [5, 6];
    swap_ends(&mut v);
    assert_eq!(v, [6, 5], "swap_ends on [5, 6]");
}

/// Short slices
#[test]
fn case_03() {
    let mut one = [9];
    swap_ends(&mut one);
    assert_eq!(one, [9], "swap_ends on [9]");
    let mut none: [i32; 0] = [];
    swap_ends(&mut none);
    assert_eq!(none, [], "swap_ends on []");
}

/// Same as the safe version
#[test]
fn case_04() {
    let mut a: Vec<i32> = (1..=9).collect();
    let mut b = a.clone();
    swap_ends(&mut a);
    b.swap(0, 8);
    assert_eq!(a, b, "swap_ends on 1..=9, compared with v.swap(0, 8)");
}
