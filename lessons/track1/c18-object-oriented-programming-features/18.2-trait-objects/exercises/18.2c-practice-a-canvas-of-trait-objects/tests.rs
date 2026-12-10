//! Hidden tests for exercise 18.2c, "Practice: A canvas of trait objects".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Components
#[test]
fn case_01() {
    assert_eq!(Button { label: "OK".into() }.draw(), "[OK]");
    assert_eq!(TextBox { text: "hi".into(), size: 4 }.draw(), "hi  |");
    assert_eq!(TextBox { text: "toolong".into(), size: 3 }.draw(), "too|");
}

/// Render a screen
#[test]
fn case_02() {
    let s = Screen { components: vec![Box::new(Button { label: "OK".into() }), Box::new(TextBox { text: "name".into(), size: 6 })] };
    assert_eq!(s.render(), "[OK]\nname  |");
}

/// Widest
#[test]
fn case_03() {
    let s = Screen { components: vec![Box::new(Button { label: "Cancel".into() }), Box::new(TextBox { text: "".into(), size: 3 })] };
    assert_eq!(s.widest(), 8);
    assert_eq!(Screen { components: vec![] }.widest(), 0);
}
