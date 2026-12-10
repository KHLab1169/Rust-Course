//! Hidden tests for exercise 9.3r, "Refactor: Let ? handle the errors".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// A pair
#[test]
fn case_01() {
    assert_eq!(parse_pair(" 3, 4"), Ok((3, 4)));
}

/// A bad pair
#[test]
fn case_02() {
    assert!(parse_pair("3,x").is_err());
    assert!(parse_pair("").is_err());
}

/// Sums
#[test]
fn case_03() {
    assert_eq!(sum_pairs(&["1,2", "3,4"]), Ok(10));
    assert!(sum_pairs(&["1,2", "oops"]).is_err());
    assert_eq!(sum_pairs(&[]), Ok(0));
}

/// Cleaned up
// forbid: [["Err\\(\\s*(\\w+)\\s*\\)\\s*=>\\s*(?:\\{\\s*)?return\\s+Err\\(\\s*\\1", "a match that returns Err(e) unchanged (use ?)"]]
