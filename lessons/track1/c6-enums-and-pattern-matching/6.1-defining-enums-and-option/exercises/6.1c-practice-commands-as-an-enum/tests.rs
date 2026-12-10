//! Hidden tests for exercise 6.1c, "Practice: Commands as an enum".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Quit and say
#[test]
fn case_01() {
    assert_eq!(describe(&Command::Quit), "quit");
    assert_eq!(describe(&Command::Say("hi".into())), "say: hi");
}

/// Move
#[test]
fn case_02() {
    assert_eq!(describe(&Command::Move { x: 3, y: -1 }), "move to (3, -1)");
}

/// Colour in hex
#[test]
fn case_03() {
    assert_eq!(describe(&Command::Color(255, 128, 0)), "color #FF8000", "describe(Color(255, 128, 0))");
    assert_eq!(describe(&Command::Color(0, 0, 0)), "color #000000", "describe(Color(0, 0, 0))");
}
