//! Hidden tests for exercise 15.5a, "Find the root".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Three levels
#[test]
fn case_01() {
    let root = new_node(1);
    let mid = new_node(2);
    let leaf = new_node(3);
    add_child(&root, &mid);
    add_child(&mid, &leaf);
    assert_eq!(root_value(&leaf), 1, "root_value of the leaf in 1 -> 2 -> 3");
    assert_eq!(root_value(&mid), 1, "root_value of the middle node in 1 -> 2 -> 3");
}

/// The root itself
#[test]
fn case_02() {
    let root = new_node(10);
    let child = new_node(20);
    add_child(&root, &child);
    assert_eq!(root_value(&root), 10, "root_value of the root");
}

/// Four levels
#[test]
fn case_03() {
    let nodes: Vec<Rc<Node>> = (1..=4).map(new_node).collect();
    for pair in nodes.windows(2) {
        add_child(&pair[0], &pair[1]);
    }
    assert_eq!(root_value(&nodes[3]), 1, "root_value of the bottom node in 1 -> 2 -> 3 -> 4");
}
