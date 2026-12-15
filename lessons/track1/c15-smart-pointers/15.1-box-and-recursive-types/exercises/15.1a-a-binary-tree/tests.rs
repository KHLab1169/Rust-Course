//! Hidden tests for exercise 15.1a, "A binary tree".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn build(values: &[i32]) -> Tree {
    values.iter().fold(Tree::Leaf, |t, &v| t.insert(v))
}

/// In order
#[test]
fn case_01() {
    assert_eq!(build(&[5, 2, 8, 1, 9]).to_vec(), vec![1, 2, 5, 8, 9], "to_vec after inserting 5, 2, 8, 1, 9");
    assert_eq!(build(&[3, 1, 2]).to_vec(), vec![1, 2, 3], "to_vec after inserting 3, 1, 2");
}

/// Contains
#[test]
fn case_02() {
    let t = build(&[5, 2, 8, 1, 9, 7]);
    for v in [5, 2, 8, 1, 9, 7] {
        assert!(t.contains(v), "contains({v}) after inserting 5, 2, 8, 1, 9, 7");
    }
    for v in [0, 3, 6, 10] {
        assert!(!t.contains(v), "contains({v}) after inserting 5, 2, 8, 1, 9, 7");
    }
}

/// An empty tree
#[test]
fn case_03() {
    assert!(Tree::Leaf.to_vec().is_empty(), "Tree::Leaf.to_vec() should be empty");
    assert!(!Tree::Leaf.contains(0), "Tree::Leaf.contains(0)");
}

/// Duplicates
#[test]
fn case_04() {
    assert_eq!(build(&[2, 3, 2]).to_vec(), vec![2, 2, 3], "to_vec after inserting 2, 3, 2");
}
