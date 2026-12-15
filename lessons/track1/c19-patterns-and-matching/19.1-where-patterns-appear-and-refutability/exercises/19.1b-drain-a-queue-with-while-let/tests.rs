//! Hidden tests for exercise 19.1b, "Drain a queue with while let".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// No follow-ups
#[test]
fn case_01() {
    assert_eq!(process(0), vec!["root"], "process(0)");
}

/// One level
#[test]
fn case_02() {
    assert_eq!(process(1), vec!["root", "root.a", "root.b"], "process(1)");
}

/// Two levels, in order
#[test]
fn case_03() {
    assert_eq!(
        process(2),
        vec!["root", "root.a", "root.b", "root.a.a", "root.a.b", "root.b.a", "root.b.b"],
        "process(2)"
    );
}

/// Three levels
#[test]
fn case_04() {
    let order = process(3);
    assert_eq!(order.len(), 15, "the number of tasks in process(3)");
    assert_eq!(order[7], "root.a.a.a", "the 8th task in process(3)");
}
