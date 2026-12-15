//! Hidden tests for exercise A3.2a, "Drain a buffer without cloning".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Moves every line, in order
#[test]
fn case_01() {
    let mut l = Logger { pending: vec![] };
    l.log("start");
    l.log("middle");
    l.log("done");
    let mut sink = vec!["old".to_string()];
    l.drain_to(&mut sink);
    assert_eq!(sink, vec!["old", "start", "middle", "done"], "the sink after draining three lines into [\"old\"]");
    assert!(l.pending.is_empty(), "pending should be empty after drain_to");
}

/// Nothing to drain
#[test]
fn case_02() {
    let mut l = Logger { pending: vec![] };
    let mut sink = vec!["kept".to_string()];
    l.drain_to(&mut sink);
    assert_eq!(sink, vec!["kept"], "the sink after draining an empty Logger");
}

/// Draining twice
#[test]
fn case_03() {
    let mut l = Logger { pending: vec![] };
    l.log("a");
    let mut sink = Vec::new();
    l.drain_to(&mut sink);
    l.log("b");
    l.drain_to(&mut sink);
    assert_eq!(sink, vec!["a", "b"], "the sink after two drains");
}

/// Moved, not cloned
// forbid: [["\\.clone\\(\\)", "a clone (move the lines instead)"], ["\\.cloned\\(\\)", "cloned() (move the lines instead)"]]
