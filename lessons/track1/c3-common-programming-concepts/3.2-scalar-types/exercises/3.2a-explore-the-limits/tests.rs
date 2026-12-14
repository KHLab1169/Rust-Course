//! Hidden tests for exercise 3.2a, "Explore the limits".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// i8 and u8
#[test]
fn case_01() {
    let text = limits();
    assert!(text.starts_with("i8: -128 to 127\nu8: 0 to 255"), "limits() returned:\n{text}");
}

/// All four types
#[test]
fn case_02() {
    assert_eq!(
        limits(),
        "i8: -128 to 127\nu8: 0 to 255\ni32: -2147483648 to 2147483647\nu64: 0 to 18446744073709551615",
        "limits()"
    );
}
