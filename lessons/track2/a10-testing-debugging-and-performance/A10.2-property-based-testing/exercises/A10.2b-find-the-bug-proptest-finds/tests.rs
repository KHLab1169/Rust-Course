//! Hidden tests for exercise A10.2b, "Find the bug proptest finds".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn fields(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| text.to_string()).collect()
}

/// Simple fields survive
#[test]
fn case_01() {
    for simple in [&["a", "b2"][..], &["one"], &["", "x", ""], &["two words", "x"]] {
        assert!(round_trips(&fields(simple)), "round_trips({simple:?}) should be true");
    }
}

/// Awkward fields don't
#[test]
fn case_02() {
    for awkward in [&["a,b"][..], &[","], &[" a"], &["a", "b "], &["x", "1,5"]] {
        assert!(!round_trips(&fields(awkward)), "round_trips({awkward:?}) should be false: different fields come back");
    }
}

/// Your counterexample
#[test]
fn case_03() {
    let found = counterexample();
    let back: Vec<String> = found.join(",").split(',').map(|field| field.trim().to_string()).collect();
    assert!(back != found, "{found:?} does come back as it was, so it isn't a counterexample");
}
