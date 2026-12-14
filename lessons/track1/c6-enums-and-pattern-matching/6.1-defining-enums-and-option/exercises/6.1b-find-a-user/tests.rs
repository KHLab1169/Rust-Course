//! Hidden tests for exercise 6.1b, "Find a user".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Known people
#[test]
fn case_01() {
    assert_eq!(find_age("ada"), Some(36), "find_age(\"ada\")");
    assert_eq!(find_age("grace"), Some(85), "find_age(\"grace\")");
    assert_eq!(find_age("linus"), Some(56), "find_age(\"linus\")");
}

/// Anyone else
#[test]
fn case_02() {
    assert_eq!(find_age("nobody"), None, "find_age(\"nobody\")");
    assert_eq!(find_age(""), None, "find_age(\"\")");
}
