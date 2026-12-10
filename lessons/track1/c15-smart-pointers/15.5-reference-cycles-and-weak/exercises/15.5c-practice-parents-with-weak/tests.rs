//! Hidden tests for exercise 15.5c, "Practice: Parents with Weak".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Path to the root
#[test]
fn case_01() {
    let root = Node::new(1);
    let two = add_child(&root, 2);
    let three = add_child(&two, 3);
    assert_eq!(path_to_root(&three), vec![3, 2, 1]);
    assert_eq!(path_to_root(&root), vec![1]);
}

/// Children are recorded
#[test]
fn case_02() {
    let root = Node::new(1);
    add_child(&root, 2);
    add_child(&root, 3);
    let values: Vec<i32> = root.children.borrow().iter().map(|c| c.value).collect();
    assert_eq!(values, vec![2, 3]);
}

/// No cycle
#[test]
fn case_03() {
    let root = Node::new(1);
    let child = add_child(&root, 2);
    assert_eq!(Rc::strong_count(&root), 1, "children must hold a Weak to the parent, not an Rc");
    assert_eq!(Rc::weak_count(&root), 1);
    drop(root);
    assert!(child.parent.borrow().upgrade().is_none(), "after the root is dropped its child has no parent");
}
