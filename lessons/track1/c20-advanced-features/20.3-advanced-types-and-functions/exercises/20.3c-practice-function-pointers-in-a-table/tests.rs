//! Hidden tests for exercise 20.3c, "Practice: Function pointers in a table".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Lookup
#[test]
fn case_01() {
    assert_eq!(operation("mul").unwrap()(6, 7), 42);
    assert_eq!(operation("sub").unwrap()(6, 7), -1);
    assert_eq!(operation("max").unwrap()(6, 7), 7);
    assert!(operation("pow").is_none());
}

/// Apply all
#[test]
fn case_02() {
    assert_eq!(apply_all(&[|x| x + 1, |x| x * x], 5), vec![6, 25]);
    assert!(apply_all(&[], 5).is_empty());
}

/// Calculate
#[test]
fn case_03() {
    assert_eq!(calculate("add", 2, 3), Ok(5));
    assert_eq!(calculate("pow", 2, 3), Err("unknown operation: pow".to_string()));
}
