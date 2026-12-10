//! Hidden tests for exercise 6.3c, "Practice: Parse a point with let...else".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Simple point
#[test]
fn case_01() {
    assert_eq!(parse_point("3,-4"), Some((3, -4)), "parse_point(\"3,-4\")");
}

/// Spaces
#[test]
fn case_02() {
    assert_eq!(parse_point(" 10 , 20 "), Some((10, 20)), "parse_point(\" 10 , 20 \")");
}

/// No comma
#[test]
fn case_03() {
    assert_eq!(parse_point("3;4"), None, "parse_point(\"3;4\")");
}

/// Bad numbers
#[test]
fn case_04() {
    assert_eq!(parse_point("a,1"), None, "parse_point(\"a,1\")");
    assert_eq!(parse_point("1,2,3"), None, "parse_point(\"1,2,3\")");
}
