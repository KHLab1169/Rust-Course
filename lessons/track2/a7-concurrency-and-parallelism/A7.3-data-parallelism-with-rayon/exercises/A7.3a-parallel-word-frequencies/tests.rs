//! Hidden tests for exercise A7.3a, "Parallel word frequencies".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn counts(pairs: &[(&str, usize)]) -> Counts {
    pairs.iter().map(|(word, n)| (word.to_string(), *n)).collect()
}

/// Counts one document
#[test]
fn case_01() {
    assert_eq!(add_doc(Counts::new(), "a b A"), counts(&[("a", 2), ("b", 1)]), "add_doc(empty, \"a b A\")");
    assert_eq!(add_doc(Counts::new(), "  Rust\n\trust  is "), counts(&[("rust", 2), ("is", 1)]), "a document with extra spaces, a tab and a newline");
}

/// Adds to earlier counts
#[test]
fn case_02() {
    let start = counts(&[("a", 2), ("z", 1)]);
    assert_eq!(add_doc(start.clone(), "a b"), counts(&[("a", 3), ("b", 1), ("z", 1)]), "add_doc({{a: 2, z: 1}}, \"a b\")");
    assert_eq!(add_doc(start.clone(), ""), start, "an empty document should change nothing");
}

/// Merges two maps
#[test]
fn case_03() {
    let (a, b) = (counts(&[("a", 2), ("b", 1)]), counts(&[("b", 3), ("c", 5)]));
    let both = counts(&[("a", 2), ("b", 4), ("c", 5)]);
    assert_eq!(merge(a.clone(), b.clone()), both, "merge({{a: 2, b: 1}}, {{b: 3, c: 5}})");
    assert_eq!(merge(b, a), both, "the same two maps the other way round");
}

/// Merges with an empty map
#[test]
fn case_04() {
    let a = counts(&[("a", 2)]);
    assert_eq!(merge(a.clone(), Counts::new()), a, "merge({{a: 2}}, empty)");
    assert_eq!(merge(Counts::new(), a.clone()), a, "merge(empty, {{a: 2}})");
}
