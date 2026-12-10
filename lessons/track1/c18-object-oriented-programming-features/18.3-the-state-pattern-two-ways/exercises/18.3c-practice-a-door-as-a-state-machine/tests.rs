//! Hidden tests for exercise 18.3c, "Practice: A door as a state machine".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Open and close
#[test]
fn case_01() {
    assert_eq!(Door::Closed.apply(Action::Open), Ok(Door::Open));
    assert_eq!(Door::Open.apply(Action::Close), Ok(Door::Closed));
}

/// Lock and unlock
#[test]
fn case_02() {
    let locked = Door::Closed.apply(Action::Lock(42)).unwrap();
    assert_eq!(locked, Door::Locked { code: 42 });
    assert_eq!(locked.apply(Action::Unlock(42)), Ok(Door::Closed));
}

/// Wrong code
#[test]
fn case_03() {
    assert_eq!(Door::Locked { code: 42 }.apply(Action::Unlock(7)), Err("wrong code".to_string()));
}

/// Impossible moves
#[test]
fn case_04() {
    assert_eq!(Door::Open.apply(Action::Lock(1)), Err("cannot lock when open".to_string()));
    assert_eq!(Door::Locked { code: 1 }.apply(Action::Open), Err("cannot open when locked".to_string()));
    assert_eq!(Door::Closed.apply(Action::Close), Err("cannot close when closed".to_string()));
}
