//! Hidden tests for exercise A15.2a, "A linked stack".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Push, peek and pop
#[test]
fn case_01() {
    let mut s = Stack::new();
    assert!(s.is_empty());
    assert_eq!(s.pop(), None::<i32>);
    s.push(1);
    s.push(2);
    s.push(3);
    assert_eq!(s.len(), 3);
    assert_eq!(s.peek(), Some(&3));
    assert_eq!(s.pop(), Some(3));
    assert_eq!(s.pop(), Some(2));
    assert_eq!(s.len(), 1);
    assert_eq!(s.pop(), Some(1));
    assert_eq!(s.pop(), None);
    assert!(s.is_empty());
}

/// Top to bottom
#[test]
fn case_02() {
    let mut s = Stack::default();
    for word in ["a", "b", "c"] {
        s.push(word.to_string());
    }
    assert_eq!(s.to_vec(), vec!["c", "b", "a"]);
    assert_eq!(s.len(), 3, "to_vec does not remove anything");
    assert_eq!(Stack::<u8>::new().to_vec(), Vec::<&u8>::new());
}

/// Reverse relinks the nodes
#[test]
fn case_03() {
    let mut s = Stack::new();
    for n in 1..=5 {
        s.push(n);
    }
    s.reverse();
    assert_eq!(s.to_vec(), vec![&1, &2, &3, &4, &5]);
    assert_eq!(s.len(), 5);
    assert_eq!(s.pop(), Some(1));
    s.reverse();
    assert_eq!(s.to_vec(), vec![&5, &4, &3, &2]);
    let mut empty: Stack<i32> = Stack::new();
    empty.reverse();
    assert!(empty.is_empty());
}

/// Works for values that cannot be cloned
#[test]
fn case_04() {
    struct Token(u32);
    let mut s = Stack::new();
    s.push(Token(1));
    s.push(Token(2));
    s.reverse();
    assert_eq!(s.pop().map(|t| t.0), Some(1));
    assert_eq!(s.peek().map(|t| t.0), Some(2));
}

/// Length stays right after mixed use
#[test]
fn case_05() {
    let mut s = Stack::new();
    s.push(1);
    s.push(2);
    s.pop();
    s.push(3);
    s.push(4);
    assert_eq!(s.len(), 3);
    assert_eq!(s.to_vec().len(), 3);
    s.pop();
    s.pop();
    s.pop();
    s.pop();
    assert_eq!(s.len(), 0);
}
