//! Hidden tests for exercise 15.3c, "Practice: Shared lists with Rc".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Shared tail
#[test]
fn case_01() {
    let a = Rc::new(List::Cons(5, Rc::new(List::Cons(10, Rc::new(List::Nil)))));
    let b = prepend(3, &a);
    let c = prepend(4, &a);
    assert_eq!((sum(&b), sum(&c)), (18, 19));
    assert_eq!(Rc::strong_count(&a), 3, "a is owned by a, b and c");
}

/// To a vector
#[test]
fn case_02() {
    let a = prepend(1, &prepend(2, &Rc::new(List::Nil)));
    assert_eq!(to_vec(&a), vec![1, 2]);
    assert!(to_vec(&List::Nil).is_empty());
}

/// Counts drop again
#[test]
fn case_03() {
    let a = Rc::new(List::Nil);
    {
        let _b = prepend(1, &a);
        assert_eq!(Rc::strong_count(&a), 2);
    }
    assert_eq!(Rc::strong_count(&a), 1);
}
