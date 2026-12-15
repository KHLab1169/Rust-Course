//! Hidden tests for exercise 15.4a, "A shared bank ledger".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// Both tellers write to one ledger
#[test]
fn case_01() {
    let ledger = Rc::new(RefCell::new(Vec::new()));
    let a = Teller { ledger: Rc::clone(&ledger) };
    let b = Teller { ledger: Rc::clone(&ledger) };
    a.deposit(100);
    b.deposit(250);
    a.deposit(-40);
    assert_eq!(*ledger.borrow(), vec![100, 250, -40], "the ledger after deposits of 100 (a), 250 (b) and -40 (a)");
}

/// Total
#[test]
fn case_02() {
    let ledger = RefCell::new(vec![100, 250, -40]);
    assert_eq!(total(&ledger), 310, "total of [100, 250, -40]");
    assert_eq!(total(&RefCell::new(Vec::new())), 0, "total of an empty ledger");
}

/// Deposit, then total
#[test]
fn case_03() {
    let ledger = Rc::new(RefCell::new(Vec::new()));
    let a = Teller { ledger: Rc::clone(&ledger) };
    a.deposit(50);
    a.deposit(-80);
    assert_eq!(total(&ledger), -30, "total after deposits of 50 and -80");
}
