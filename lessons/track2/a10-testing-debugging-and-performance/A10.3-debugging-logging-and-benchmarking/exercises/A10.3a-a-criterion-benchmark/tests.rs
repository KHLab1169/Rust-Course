//! Hidden tests for exercise A10.3a, "A criterion benchmark".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

const TEXTS: [(&str, usize); 6] = [("the quick brown fox", 5), ("", 0), ("rhythm", 0), ("aeiou", 5), ("café naïve", 3), ("queueing, 24 times", 7)];

/// With match
#[test]
fn case_01() {
    for (text, vowels) in TEXTS {
        assert_eq!(by_match(text), vowels, "by_match({text:?})");
    }
}

/// With contains
#[test]
fn case_02() {
    for (text, vowels) in TEXTS {
        assert_eq!(by_contains(text), vowels, "by_contains({text:?})");
    }
}
