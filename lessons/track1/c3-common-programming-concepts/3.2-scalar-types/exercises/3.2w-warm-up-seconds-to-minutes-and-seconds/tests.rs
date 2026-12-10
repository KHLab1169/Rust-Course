//! Hidden tests for exercise 3.2w, "Warm-up: Seconds to minutes and seconds".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// One minute and one second
#[test]
fn case_01() {
    assert_eq!(min_sec(61), "1 min 1 s", "min_sec(61)");
}

/// A few minutes
#[test]
fn case_02() {
    assert_eq!(min_sec(125), "2 min 5 s", "min_sec(125)");
}

/// Less than a minute
#[test]
fn case_03() {
    assert_eq!(min_sec(59), "0 min 59 s", "min_sec(59)");
}

/// Nothing left over
#[test]
fn case_04() {
    assert_eq!(min_sec(180), "3 min 0 s", "min_sec(180)");
}
