//! Hidden tests for exercise 16.3c, "Practice: Shared state with Arc and Mutex".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Add and count
#[test]
fn case_01() {
    let inv = Inventory::new();
    inv.add("bolt", 5);
    inv.add("bolt", -2);
    assert_eq!(inv.count("bolt"), 3);
    assert_eq!(inv.count("nut"), 0);
}

/// Clones share
#[test]
fn case_02() {
    let a = Inventory::new();
    let b = a.clone();
    b.add("x", 1);
    assert_eq!(a.count("x"), 1, "a clone must share the same map");
}

/// Many threads
#[test]
fn case_03() {
    assert_eq!(stress(8, 1000), 8000);
    assert_eq!(stress(1, 5), 5);
}
