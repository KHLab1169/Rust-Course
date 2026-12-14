//! Hidden tests for exercise 10.1b, "Generic stack".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Last in, first out
#[test]
fn case_01() {
    let mut s = Stack::new();
    s.push("a");
    s.push("b");
    assert_eq!(s.pop(), Some("b"), "pop after pushing a then b");
    assert_eq!(s.pop(), Some("a"), "the second pop");
}

/// Peek doesn't remove
#[test]
fn case_02() {
    let mut s = Stack::new();
    s.push(1);
    s.push(2);
    assert_eq!(s.peek(), Some(&2), "peek after pushing 1 then 2");
    assert_eq!(s.len(), 2, "len after peek");
}

/// Length and empty
#[test]
fn case_03() {
    let mut s = Stack::new();
    assert!(s.is_empty(), "a new stack should be empty");
    s.push(7);
    assert!(!s.is_empty(), "a stack with one item isn't empty");
    assert_eq!(s.len(), 1, "len with one item");
}

/// Empty stack
#[test]
fn case_04() {
    let mut s: Stack<i32> = Stack::new();
    assert_eq!(s.pop(), None, "pop on an empty stack");
    assert_eq!(s.peek(), None, "peek on an empty stack");
}
