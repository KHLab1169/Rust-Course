//! Hidden tests for exercise A1.3b, "A vending machine".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Buying
#[test]
fn case_01() {
    let s = State::Idle.next(Event::InsertCoin(200)).unwrap();
    assert_eq!(s, State::HasMoney(200), "Idle, then InsertCoin(200)");
    assert_eq!(s.next(Event::Select("gum".into(), 150)), Ok(State::Dispensing("gum".into())), "HasMoney(200), then Select gum at 150");
}

/// Coins add up
#[test]
fn case_02() {
    let s = State::Idle.next(Event::InsertCoin(100)).unwrap().next(Event::InsertCoin(50)).unwrap();
    assert_eq!(s, State::HasMoney(150), "InsertCoin(100), then InsertCoin(50)");
    assert_eq!(s.next(Event::Select("chips".into(), 150)), Ok(State::Dispensing("chips".into())), "exactly enough money");
}

/// Not enough money
#[test]
fn case_03() {
    assert_eq!(State::HasMoney(100).next(Event::Select("chips".into(), 150)), Err("need 50 more".to_string()), "HasMoney(100), then Select chips at 150");
}

/// Cancel
#[test]
fn case_04() {
    assert_eq!(State::HasMoney(70).next(Event::Cancel), Ok(State::Idle), "HasMoney(70), then Cancel");
}

/// Events that aren't allowed
#[test]
fn case_05() {
    assert_eq!(State::Idle.next(Event::Cancel), Err("event not allowed in Idle".to_string()), "Idle, then Cancel");
    assert_eq!(State::Idle.next(Event::Select("gum".into(), 1)), Err("event not allowed in Idle".to_string()), "Idle, then Select");
    assert_eq!(
        State::Dispensing("gum".into()).next(Event::InsertCoin(5)),
        Err("event not allowed in Dispensing(\"gum\")".to_string()),
        "Dispensing, then InsertCoin"
    );
}
