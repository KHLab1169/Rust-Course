//! Hidden tests for exercise 20.3a, "A calculator table".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// The four operations
#[test]
fn case_01() {
    assert_eq!(eval(6.0, "*", 7.0), Some(42.0), "eval(6.0, \"*\", 7.0)");
    assert_eq!(eval(2.5, "+", 0.5), Some(3.0), "eval(2.5, \"+\", 0.5)");
    assert_eq!(eval(1.0, "-", 4.0), Some(-3.0), "eval(1.0, \"-\", 4.0)");
    assert_eq!(eval(1.0, "/", 4.0), Some(0.25), "eval(1.0, \"/\", 4.0)");
}

/// Unknown operators
#[test]
fn case_02() {
    assert_eq!(eval(2.0, "^", 3.0), None, "eval(2.0, \"^\", 3.0)");
    assert_eq!(eval(1.0, "", 2.0), None, "eval(1.0, \"\", 2.0)");
}

/// The table
#[test]
fn case_03() {
    let table = ops();
    let mut keys: Vec<&str> = table.keys().copied().collect();
    keys.sort();
    assert_eq!(keys, vec!["*", "+", "-", "/"], "the operators in ops()");
    assert_eq!(table["*"](3.0, 4.0), 12.0, "calling the \"*\" entry directly");
}
