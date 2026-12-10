//! Hidden tests for exercise 19.1c, "Practice: A stack calculator with while let".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Simple expressions
#[test]
fn case_01() {
    assert_eq!(eval_rpn("3 4 + 2 *"), Some(14));
    assert_eq!(eval_rpn("10 2 -"), Some(8), "the second value popped is the left operand");
    assert_eq!(eval_rpn("20 4 /"), Some(5));
}

/// Negative numbers
#[test]
fn case_02() {
    assert_eq!(eval_rpn("-3 2 *"), Some(-6));
}

/// Malformed
#[test]
fn case_03() {
    for bad in ["", "1 +", "1 2", "1 2 ^", "4 0 /"] {
        assert_eq!(eval_rpn(bad), None, "eval_rpn({bad:?})");
    }
}
