//! Hidden tests for exercise 7.1c, "Practice: Keep main thin".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Name only
#[test]
fn case_01() {
    assert_eq!(parse_args(&["Ada"]), Ok(Config { name: "Ada".into(), times: 1 }));
}

/// Name and times
#[test]
fn case_02() {
    assert_eq!(parse_args(&["Ada", "3"]), Ok(Config { name: "Ada".into(), times: 3 }));
}

/// No arguments
#[test]
fn case_03() {
    assert_eq!(parse_args(&[]), Err("usage: greet NAME [TIMES]".to_string()));
}

/// Bad times
#[test]
fn case_04() {
    for bad in ["0", "-2", "x"] {
        assert_eq!(parse_args(&["Ada", bad]), Err("TIMES must be a positive number".to_string()), "parse_args([Ada, {bad}])");
    }
}
