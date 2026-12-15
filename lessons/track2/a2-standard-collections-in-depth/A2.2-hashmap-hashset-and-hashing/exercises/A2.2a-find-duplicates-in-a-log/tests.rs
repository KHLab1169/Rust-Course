//! Hidden tests for exercise A2.2a, "Find duplicates in a log".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Repeated ids
#[test]
fn case_01() {
    assert_eq!(duplicates(&["r1", "r2", "r1", "r3", "r2", "r1"]), vec!["r1", "r2"], "duplicates of r1 r2 r1 r3 r2 r1");
}

/// Each listed once, sorted
#[test]
fn case_02() {
    assert_eq!(duplicates(&["d", "a", "c", "a", "d", "b", "c", "a"]), vec!["a", "c", "d"], "duplicates of d a c a d b c a");
}

/// No repeats
#[test]
fn case_03() {
    assert!(duplicates(&["x", "y"]).is_empty(), "duplicates of x y");
    assert!(duplicates(&[]).is_empty(), "duplicates of no ids");
}

/// Exact matches only
#[test]
fn case_04() {
    assert!(duplicates(&["R1", "r1"]).is_empty(), "duplicates of R1 r1");
}
