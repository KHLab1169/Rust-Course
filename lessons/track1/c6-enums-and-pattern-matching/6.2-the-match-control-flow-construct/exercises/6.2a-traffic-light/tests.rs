//! Hidden tests for exercise 6.2a, "Traffic light".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// The order
#[test]
fn case_01() {
    assert_eq!(Light::Red.next(), Light::Green, "Light::Red.next()");
    assert_eq!(Light::Green.next(), Light::Yellow, "Light::Green.next()");
    assert_eq!(Light::Yellow.next(), Light::Red, "Light::Yellow.next()");
}

/// How long each stays on
#[test]
fn case_02() {
    assert_eq!(Light::Red.seconds(), 30, "Light::Red.seconds()");
    assert_eq!(Light::Green.seconds(), 25, "Light::Green.seconds()");
    assert_eq!(Light::Yellow.seconds(), 4, "Light::Yellow.seconds()");
}

/// A full cycle
#[test]
fn case_03() {
    assert_eq!(Light::Green.next().next().next(), Light::Green, "three steps from Green");
}
