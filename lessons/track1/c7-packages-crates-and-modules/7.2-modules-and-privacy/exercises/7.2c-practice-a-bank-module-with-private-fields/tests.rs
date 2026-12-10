//! Hidden tests for exercise 7.2c, "Practice: A bank module with private fields".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Deposit and withdraw
#[test]
fn case_01() {
    let mut a = bank::Account::new("Ada");
    a.deposit(100);
    assert_eq!(a.withdraw(30), Ok(()));
    assert_eq!(a.balance(), 70);
    assert_eq!(a.owner, "Ada");
}

/// Refused withdrawal
#[test]
fn case_02() {
    let mut a = bank::Account::new("Ben");
    a.deposit(10);
    assert_eq!(a.withdraw(11), Err("insufficient funds".to_string()));
    assert_eq!(a.balance(), 10, "A refused withdrawal must not change the balance");
}

/// Exact balance
#[test]
fn case_03() {
    let mut a = bank::Account::new("Cy");
    a.deposit(10);
    assert_eq!(a.withdraw(10), Ok(()));
    assert_eq!(a.balance(), 0);
}
