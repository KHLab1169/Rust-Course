//! Hidden tests for exercise 4.3c, "Practice: Borrow to read, borrow to change".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Count characters
#[test]
fn case_01() {
    assert_eq!(count_char("banana", 'a'), 3, "count_char(\"banana\", 'a')");
    assert_eq!(count_char("banana", 'z'), 0, "count_char(\"banana\", 'z')");
}

/// Capitalise in place
#[test]
fn case_02() {
    let mut s = String::from("rust");
    capitalise_first(&mut s);
    assert_eq!(s, "Rust", "capitalise_first on \"rust\"");
}

/// Empty and accented
#[test]
fn case_03() {
    let mut e = String::new();
    capitalise_first(&mut e);
    assert_eq!(e, "");
    let mut a = String::from("élan");
    capitalise_first(&mut a);
    assert_eq!(a, "Élan", "capitalise_first on \"élan\"");
}
