//! Hidden tests for exercise 13.1a, "A counter factory".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Counts up from 1
#[test]
fn case_01() {
    let mut next = make_counter();
    assert_eq!(next(), 1, "first call");
    assert_eq!(next(), 2, "second call");
    assert_eq!(next(), 3, "third call");
}

/// Independent counters
#[test]
fn case_02() {
    let mut a = make_counter();
    let mut b = make_counter();
    a();
    a();
    assert_eq!(b(), 1, "a new counter's first call, after another counter was called twice");
    assert_eq!(a(), 3, "the first counter's third call");
}

/// A hundred calls
#[test]
fn case_03() {
    let mut next = make_counter();
    let mut last = 0;
    for _ in 0..100 {
        last = next();
    }
    assert_eq!(last, 100, "the 100th call");
}
