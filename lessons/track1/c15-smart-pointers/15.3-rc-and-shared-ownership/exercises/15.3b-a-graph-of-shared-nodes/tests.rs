//! Hidden tests for exercise 15.3b, "A graph of shared nodes".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Names from A
#[test]
fn case_01() {
    let (a, _d) = build();
    assert_eq!(names(&a), vec!["A", "B", "D", "C", "D"], "names(&a)");
}

/// One shared D
#[test]
fn case_02() {
    let (a, d) = build();
    assert_eq!(Rc::strong_count(&d), 3, "D's strong count: d, and one for each of B and C");
    for child in &a.children {
        assert!(Rc::ptr_eq(&child.children[0], &d), "{}'s child should be the same D that build returns", child.name);
    }
}

/// A node on its own
#[test]
fn case_03() {
    let x = Node { name: "X", children: vec![] };
    assert_eq!(names(&x), vec!["X"], "names of a node with no children");
}
