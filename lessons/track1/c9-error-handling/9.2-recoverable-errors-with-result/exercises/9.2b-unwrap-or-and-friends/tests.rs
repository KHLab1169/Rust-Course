//! Hidden tests for exercise 9.2b, "unwrap_or and friends".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Numbers that parse
#[test]
fn case_01() {
    assert_eq!(three_ways("42"), "42: 42 42 ok 42", "three_ways(\"42\")");
    assert_eq!(three_ways("-7"), "-7: -7 -7 ok -7", "three_ways(\"-7\")");
}

/// Not a number
#[test]
fn case_02() {
    assert_eq!(three_ways("x"), "x: 0 0 error: invalid digit found in string", "three_ways(\"x\")");
}

/// Empty
#[test]
fn case_03() {
    assert_eq!(three_ways(""), ": 0 0 error: cannot parse integer from empty string", "three_ways(\"\")");
}
