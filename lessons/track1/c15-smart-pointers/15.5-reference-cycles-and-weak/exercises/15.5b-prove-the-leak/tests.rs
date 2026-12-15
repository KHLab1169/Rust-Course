//! Hidden tests for exercise 15.5b, "Prove the leak".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// The links
#[test]
fn case_01() {
    let a = pal("a");
    let b = pal("b");
    link(&a, &b);
    let forward = a.strong.borrow().clone();
    assert!(forward.is_some_and(|p| Rc::ptr_eq(&p, &b)), "a's strong link should point to b");
    let back = b.weak.borrow().as_ref().and_then(|w| w.upgrade());
    assert!(back.is_some_and(|p| Rc::ptr_eq(&p, &a)), "b's weak link should point back to a");
}

/// Counts
#[test]
fn case_02() {
    let a = pal("a");
    let b = pal("b");
    link(&a, &b);
    assert_eq!(Rc::strong_count(&a), 1, "a's strong count: only the variable a owns it");
    assert_eq!(Rc::strong_count(&b), 2, "b's strong count: the variable b and a's strong link");
    assert_eq!(Rc::weak_count(&a), 1, "a's weak count: b's back link");
}

/// Both are dropped
#[test]
fn case_03() {
    let (wa, wb) = {
        let a = pal("a");
        let b = pal("b");
        link(&a, &b);
        (Rc::downgrade(&a), Rc::downgrade(&b))
    };
    assert!(wa.upgrade().is_none(), "a should be dropped at the end of its block");
    assert!(wb.upgrade().is_none(), "b should be dropped at the end of its block");
}
