//! Hidden tests for exercise 15.2c, "Practice: Drop guards and Deref".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Ends with its scope
#[test]
fn case_01() {
    let mut log = Vec::new();
    {
        let _a = Guard::new("a", &mut log);
    }
    log.push("after".to_string());
    assert_eq!(log, vec!["start a", "end a", "after"]);
}

/// One after another
#[test]
fn case_02() {
    let mut log = Vec::new();
    {
        let _a = Guard::new("a", &mut log);
    }
    {
        let _b = Guard::new("b", &mut log);
    }
    assert_eq!(log, vec!["start a", "end a", "start b", "end b"]);
}

/// Early drop
#[test]
fn case_03() {
    let mut log = Vec::new();
    let g = Guard::new("x", &mut log);
    drop(g);
    log.push("after".to_string());
    assert_eq!(log, vec!["start x", "end x", "after"]);
}

/// Deref to str
#[test]
fn case_04() {
    let n = Name("Ferris".to_string());
    assert_eq!(n.len(), 6);
    assert!(n.starts_with("Fer"));
    assert_eq!(n.to_uppercase(), "FERRIS");
}
