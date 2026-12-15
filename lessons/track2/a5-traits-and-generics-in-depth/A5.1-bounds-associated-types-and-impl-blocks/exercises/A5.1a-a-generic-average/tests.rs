//! Hidden tests for exercise A5.1a, "A generic average".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Different number types
#[test]
fn case_01() {
    assert_eq!(average(vec![1u32, 2, 3, 4]), Some(2.5), "average of vec![1u32, 2, 3, 4]");
    assert_eq!(average([2.5f32, 3.5]), Some(3.0), "average of [2.5f32, 3.5]");
    assert_eq!(average([1u16, 3]), Some(2.0), "average of [1u16, 3]");
}

/// An iterator chain
#[test]
fn case_02() {
    assert_eq!(average((1..=10u8).filter(|n| n % 2 == 0)), Some(6.0), "average of the even numbers 2 to 10");
}

/// Empty and single
#[test]
fn case_03() {
    assert_eq!(average(Vec::<u32>::new()), None, "average of an empty Vec");
    assert_eq!(average([7i32]), Some(7.0), "average of [7]");
}
