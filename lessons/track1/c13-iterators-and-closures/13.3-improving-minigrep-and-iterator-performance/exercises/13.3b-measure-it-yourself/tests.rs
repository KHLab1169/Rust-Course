//! Hidden tests for exercise 13.3b, "Measure it yourself".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

const POEM: &str = "I'm nobody! Who are you?\nAre you nobody, too?\n\nThen there's a pair of us";

/// The loop version
#[test]
fn case_01() {
    assert_eq!(search_loop("nobody", POEM), ["I'm nobody! Who are you?", "Are you nobody, too?"]);
    assert_eq!(search_loop("pair", POEM), ["Then there's a pair of us"]);
    assert!(search_loop("frog", POEM).is_empty(), "no line has frog in it");
}

/// The iterator version
#[test]
fn case_02() {
    assert_eq!(search_iter("nobody", POEM), ["I'm nobody! Who are you?", "Are you nobody, too?"]);
    assert_eq!(search_iter("pair", POEM), ["Then there's a pair of us"]);
    assert!(search_iter("frog", POEM).is_empty(), "no line has frog in it");
}

/// The same on a large text
#[test]
fn case_03() {
    let big = "the quick brown fox\njumps over the lazy dog\n".repeat(1_000);
    assert_eq!(search_loop("lazy", &big).len(), 1_000, "search_loop on 2,000 lines");
    assert_eq!(search_iter("lazy", &big).len(), 1_000, "search_iter on 2,000 lines");
}
