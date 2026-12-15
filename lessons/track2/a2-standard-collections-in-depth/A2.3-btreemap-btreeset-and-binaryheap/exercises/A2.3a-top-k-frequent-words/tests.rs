//! Hidden tests for exercise A2.3a, "Top K frequent words".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn pairs(v: &[(&str, usize)]) -> Vec<(String, usize)> {
    v.iter().map(|&(w, c)| (w.to_string(), c)).collect()
}

/// Most frequent first
#[test]
fn case_01() {
    assert_eq!(top_k("b a c a b a d", 2), pairs(&[("a", 3), ("b", 2)]), "top_k(\"b a c a b a d\", 2)");
}

/// Ties in alphabetical order
#[test]
fn case_02() {
    assert_eq!(top_k("x y z y x", 2), pairs(&[("x", 2), ("y", 2)]), "top_k(\"x y z y x\", 2)");
    assert_eq!(top_k("pear fig apple", 3), pairs(&[("apple", 1), ("fig", 1), ("pear", 1)]), "top_k(\"pear fig apple\", 3)");
}

/// k larger than the number of words
#[test]
fn case_03() {
    assert_eq!(top_k("a a b", 5), pairs(&[("a", 2), ("b", 1)]), "top_k(\"a a b\", 5)");
}

/// k of 0
#[test]
fn case_04() {
    assert!(top_k("a a b", 0).is_empty(), "top_k(\"a a b\", 0)");
}
