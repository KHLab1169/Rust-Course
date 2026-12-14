//! Hidden tests for exercise 10.1a, "A generic pair".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// The larger value
#[test]
fn case_01() {
    assert_eq!(Pair::new(3, 9).larger(), &9, "Pair::new(3, 9).larger()");
    assert_eq!(Pair::new(9, 3).larger(), &9, "Pair::new(9, 3).larger()");
    assert_eq!(Pair::new("pear", "apple").larger(), &"pear", "Pair::new(\"pear\", \"apple\").larger()");
}

/// Equal values
#[test]
fn case_02() {
    let p = Pair::new(5, 5);
    assert!(std::ptr::eq(p.larger(), &p.a), "with equal values, larger should return a reference to a");
}

/// Swap
#[test]
fn case_03() {
    assert_eq!(Pair::new("x", "y").swap(), Pair::new("y", "x"), "Pair::new(\"x\", \"y\").swap()");
}
