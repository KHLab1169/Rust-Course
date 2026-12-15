//! Hidden tests for exercise A12.3a, "Wrap getenv safely".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Same as std for PATH
#[test]
fn case_01() {
    assert_eq!(c_getenv("PATH"), std::env::var("PATH").ok(), "c_getenv(\"PATH\") compared with std::env::var");
}

/// A variable that isn't set
#[test]
fn case_02() {
    assert_eq!(c_getenv("SURELY_NOT_SET_12345"), None, "c_getenv of a variable that isn't set");
}

/// A name with a NUL byte
#[test]
fn case_03() {
    assert_eq!(c_getenv("A\0B"), None, "c_getenv(\"A\\0B\")");
}

/// A variable set by the test
#[test]
fn case_04() {
    // SAFETY: the grader runs the tests one at a time, so no other thread reads the environment.
    unsafe { std::env::set_var("COURSE_C_GETENV_TEST", "hello there") };
    assert_eq!(c_getenv("COURSE_C_GETENV_TEST"), Some("hello there".to_string()), "c_getenv of a variable set to \"hello there\"");
    unsafe { std::env::remove_var("COURSE_C_GETENV_TEST") };
}
