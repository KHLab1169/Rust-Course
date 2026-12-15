//! Hidden tests for exercise A9.1b, "A counting macro with internal rules".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Counting
#[test]
fn case_01() {
    assert_eq!(count!(), 0, "count!()");
    assert_eq!(count!(x), 1, "count!(x)");
    assert_eq!(count!(x, y), 2, "count!(x, y)");
    assert_eq!(count!(a, b, c, d,), 4, "count!(a, b, c, d,) with a trailing comma");
}

/// A constant
#[test]
fn case_02() {
    const N: usize = count!(a, b, c);
    let arr = [0u8; N];
    assert_eq!(arr.len(), 3, "an array of length count!(a, b, c)");
    assert_eq!(count!((a, b), c), 2, "count!((a, b), c)");
}

/// fixed_list!
#[test]
fn case_03() {
    let list: [i32; 3] = fixed_list![10, 20, 30];
    assert_eq!(list, [10, 20, 30], "fixed_list![10, 20, 30]");
}
