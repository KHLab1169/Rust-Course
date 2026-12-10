//! Hidden tests for exercise 19.2c, "Practice: Classify with ranges, guards and bindings".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Numbers
#[test]
fn case_01() {
    assert_eq!(classify(-4), "negative");
    assert_eq!(classify(0), "zero");
    assert_eq!(classify(7), "small 7");
}

/// Teens
#[test]
fn case_02() {
    assert_eq!(classify(14), "even teen");
    assert_eq!(classify(13), "odd teen");
    assert_eq!(classify(19), "odd teen");
}

/// Big
#[test]
fn case_03() {
    for n in [10, 11, 12, 20, 1000] {
        assert_eq!(classify(n), "big", "classify({n})");
    }
}

/// Points
#[test]
fn case_04() {
    assert_eq!(describe_point((0, 0)), "origin");
    assert_eq!(describe_point((5, 0)), "on the x axis");
    assert_eq!(describe_point((0, -2)), "on the y axis");
    assert_eq!(describe_point((3, 3)), "on the diagonal");
    assert_eq!(describe_point((1, 2)), "elsewhere");
}
