//! Hidden tests for exercise 6.3a, "Only the errors".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Some found, some missing
#[test]
fn case_01() {
    let results = [Some("ok"), None, Some("done"), None, None];
    assert_eq!(report(&results), "got ok\ngot done\n3 missing", "report of [ok, -, done, -, -]");
}

/// Nothing missing
#[test]
fn case_02() {
    assert_eq!(report(&[Some("a"), Some("b")]), "got a\ngot b\n0 missing", "report of [a, b]");
}

/// Empty
#[test]
fn case_03() {
    assert_eq!(report(&[]), "0 missing", "report of []");
}
