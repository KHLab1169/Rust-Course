//! Hidden tests for exercise 18.2b, "Generic or dyn".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Generic
#[test]
fn case_01() {
    assert_eq!(render_all(&[Button("Save"), Button("Quit")]), vec!["[Save]", "[Quit]"], "render_all of two Buttons");
    assert_eq!(render_all(&[Label("a"), Label("b")]), vec!["a", "b"], "render_all of two Labels");
}

/// Mixed, with dyn
#[test]
fn case_02() {
    assert_eq!(render_dyn(&[&Label("Name:"), &Button("OK")]), vec!["Name:", "[OK]"], "render_dyn of a Label and a Button");
}

/// Empty
#[test]
fn case_03() {
    let none: [Button; 0] = [];
    assert!(render_all(&none).is_empty(), "render_all of an empty slice");
    assert!(render_dyn(&[]).is_empty(), "render_dyn of an empty slice");
}
