//! Hidden tests for exercise 8.3x, "Weekly challenge: The most common word".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Counts
#[test]
fn case_01() {
    let c = counts("the cat The dog");
    assert_eq!(c.get("the"), Some(&2), "\"the\" appears twice");
    assert_eq!(c.get("cat"), Some(&1));
    assert_eq!(c.len(), 3, "three different words");
}

/// Most common
#[test]
fn case_02() {
    assert_eq!(most_common("the cat The dog"), Some(("the".to_string(), 2)));
}

/// Ties are alphabetical
#[test]
fn case_03() {
    assert_eq!(most_common("b a c a b"), Some(("a".to_string(), 2)));
    assert_eq!(most_common("b a"), Some(("a".to_string(), 1)));
}

/// Empty
#[test]
fn case_04() {
    assert_eq!(most_common(""), None, "most_common(\"\")");
}
