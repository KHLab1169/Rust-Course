//! Hidden tests for exercise 15.2b, "Deref for a wrapper".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Length
#[test]
fn case_01() {
    assert_eq!(Name(String::from("noor")).len(), 4, "Name(\"noor\").len()");
}

/// Passed as a &str
#[test]
fn case_02() {
    let n = Name(String::from("noor"));
    assert_eq!(shout(&n), "NOOR", "shout(&Name(\"noor\"))");
}

/// The whole name
#[test]
fn case_03() {
    let n = Name(String::from("Ada Lovelace"));
    let s: &str = &n;
    assert_eq!(s, "Ada Lovelace", "a Name(\"Ada Lovelace\") used as a &str");
    assert_eq!(n.len(), 12, "Name(\"Ada Lovelace\").len()");
    assert!(n.ends_with("lace"), "Name(\"Ada Lovelace\").ends_with(\"lace\")");
}
