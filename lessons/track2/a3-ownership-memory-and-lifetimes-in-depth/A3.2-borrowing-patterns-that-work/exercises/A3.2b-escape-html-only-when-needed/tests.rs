//! Hidden tests for exercise A3.2b, "Escape HTML only when needed".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Borrowed when clean
#[test]
fn case_01() {
    assert!(matches!(escape_html("hello"), Cow::Borrowed("hello")), "escape_html(\"hello\") should be Cow::Borrowed");
    assert!(matches!(escape_html(""), Cow::Borrowed("")), "escape_html(\"\") should be Cow::Borrowed");
    assert!(matches!(escape_html("café's"), Cow::Borrowed(_)), "escape_html(\"café's\") should be Cow::Borrowed");
}

/// Owned when escaped
#[test]
fn case_02() {
    let r = escape_html("a<b");
    assert!(matches!(r, Cow::Owned(_)), "escape_html(\"a<b\") should be Cow::Owned");
    assert_eq!(r, "a&lt;b", "escape_html(\"a<b\")");
}

/// All four characters
#[test]
fn case_03() {
    assert_eq!(
        escape_html("<b>\"bold\" & brave</b>"),
        "&lt;b&gt;&quot;bold&quot; &amp; brave&lt;/b&gt;",
        "escape_html of a bold tag with quotes and &"
    );
}

/// Quotes alone
#[test]
fn case_04() {
    assert_eq!(escape_html("say \"hi\""), "say &quot;hi&quot;", "escape_html of a string with only quotes");
}
