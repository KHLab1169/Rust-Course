//! Hidden tests for exercise 5.3a, "A bank account".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// A new account
#[test]
fn case_01() {
    let acc = Account::new("Noor");
    assert_eq!(acc.owner, "Noor", "the owner of Account::new(\"Noor\")");
    assert_eq!(acc.balance(), 0, "the balance of a new account");
}

/// Deposit and withdraw
#[test]
fn case_02() {
    let mut acc = Account::new("Noor");
    acc.deposit(100);
    assert_eq!(acc.balance(), 100, "after deposit(100)");
    assert!(acc.withdraw(30), "withdraw(30) with 100 in the account");
    assert_eq!(acc.balance(), 70, "after withdraw(30)");
}

/// Refuses to overdraw
#[test]
fn case_03() {
    let mut acc = Account::new("Noor");
    acc.deposit(70);
    assert!(!acc.withdraw(500), "withdraw(500) with 70 in the account");
    assert_eq!(acc.balance(), 70, "the balance after a refused withdrawal");
}

/// The whole balance
#[test]
fn case_04() {
    let mut acc = Account::new("Noor");
    acc.deposit(70);
    assert!(acc.withdraw(70), "withdraw(70) with 70 in the account");
    assert_eq!(acc.balance(), 0, "after withdrawing everything");
}
