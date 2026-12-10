//! Hidden tests for exercise 9.3x, "Weekly challenge: Parse settings with Result and ?".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// A good line
#[test]
fn case_01() {
    assert_eq!(parse_line(" width = 80"), Ok(("width".to_string(), 80)));
}

/// Errors
#[test]
fn case_02() {
    assert_eq!(parse_line("width 80"), Err("missing =".to_string()));
    assert_eq!(parse_line(" =3"), Err("empty key".to_string()));
    assert_eq!(parse_line("depth=deep"), Err("bad number: deep".to_string()));
}

/// Total
#[test]
fn case_03() {
    assert_eq!(total(&["a=1", "b=2", "c=-4"]), Ok(-1));
    assert_eq!(total(&[]), Ok(0));
}

/// Total stops at the first error
#[test]
fn case_04() {
    assert_eq!(total(&["a=1", "oops", "b=x"]), Err("missing =".to_string()));
}
