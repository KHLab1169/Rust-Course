//! Hidden tests for exercise 8.2b, "Capitalise each word".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Mixed case
#[test]
fn case_01() {
    assert_eq!(title_case("hELLO wORLD"), "Hello World", "title_case(\"hELLO wORLD\")");
    assert_eq!(title_case("hELLO wORLD from rust"), "Hello World From Rust", "title_case(\"hELLO wORLD from rust\")");
}

/// Extra spaces
#[test]
fn case_02() {
    assert_eq!(title_case("a  b"), "A B", "title_case(\"a  b\")");
}

/// Empty
#[test]
fn case_03() {
    assert_eq!(title_case(""), "", "title_case(\"\")");
}
