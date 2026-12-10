//! Hidden tests for exercise 18.1c, "Practice: A bounded stack that keeps its promises".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Push, peek and pop
#[test]
fn case_01() {
    let mut s = BoundedStack::new(3);
    assert!(s.is_empty());
    assert_eq!(s.push(1), Ok(()));
    assert_eq!(s.push(2), Ok(()));
    assert_eq!(s.peek(), Some(&2));
    assert_eq!(s.pop(), Some(2));
    assert_eq!(s.len(), 1);
}

/// Full stack gives the value back
#[test]
fn case_02() {
    let mut s = BoundedStack::new(2);
    s.push(1).unwrap();
    s.push(2).unwrap();
    assert_eq!(s.push(3), Err(3));
    assert_eq!(s.len(), 2);
}

/// Average stays up to date
#[test]
fn case_03() {
    let mut s = BoundedStack::new(5);
    assert_eq!(s.average(), None);
    for v in [2, 4, 9] { s.push(v).unwrap(); }
    assert_eq!(s.average(), Some(5.0));
    s.pop();
    assert_eq!(s.average(), Some(3.0), "after popping 9");
    s.pop();
    s.pop();
    assert_eq!(s.pop(), None);
    assert_eq!(s.average(), None);
}
