//! Hidden tests for exercise A9.3a, "An HTML DSL".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Text
#[test]
fn case_01() {
    assert_eq!(html!("plain"), "plain", "html!(\"plain\")");
}

/// Nested tags
#[test]
fn case_02() {
    assert_eq!(html!(div { p { "Hello" } p { "World" } }), "<div><p>Hello</p><p>World</p></div>", "a div with two paragraphs");
    assert_eq!(html!(ul { li { "a" } li { "b" } }), "<ul><li>a</li><li>b</li></ul>", "a list with two items");
}

/// An empty tag
#[test]
fn case_03() {
    assert_eq!(html!(br {}), "<br></br>", "html!(br {{}})");
}

/// Text and tags mixed
#[test]
fn case_04() {
    assert_eq!(html!(p { "a " b { "bold" } " c" }), "<p>a <b>bold</b> c</p>", "a paragraph with text around a bold tag");
}
