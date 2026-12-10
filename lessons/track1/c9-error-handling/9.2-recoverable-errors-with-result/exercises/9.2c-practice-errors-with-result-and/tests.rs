//! Hidden tests for exercise 9.2c, "Practice: Errors with Result and ?".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Adds the lines
#[test]
fn case_01() {
    assert_eq!(sum_lines("1\n2\n\n 3 "), Ok(6));
    assert_eq!(sum_lines("-5\n5"), Ok(0));
}

/// Empty
#[test]
fn case_02() {
    assert_eq!(sum_lines(""), Ok(0));
}

/// Names the bad line
#[test]
fn case_03() {
    assert_eq!(sum_lines("4\nfive"), Err("line 2: 'five' is not a number".to_string()));
    assert_eq!(sum_lines("1\n\n x "), Err("line 3: 'x' is not a number".to_string()));
}
