//! Hidden tests for exercise A4.1a, "A bank transfer error".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn accounts() -> HashMap<String, u64> {
    HashMap::from([("noor".to_string(), 20), ("sam".to_string(), 0)])
}

/// A transfer
#[test]
fn case_01() {
    let mut a = accounts();
    assert_eq!(transfer(&mut a, "noor", "sam", 15), Ok(()), "noor sends 15 of 20 to sam");
    assert_eq!((a["noor"], a["sam"]), (5, 15), "balances after the transfer");
    assert_eq!(transfer(&mut a, "noor", "sam", 5), Ok(()), "noor sends the whole remaining balance");
    assert_eq!((a["noor"], a["sam"]), (0, 20), "balances after sending everything");
}

/// Insufficient funds
#[test]
fn case_02() {
    let mut a = accounts();
    match transfer(&mut a, "noor", "sam", 50) {
        Err(TransferError::InsufficientFunds { needed, available }) => {
            assert_eq!((needed, available), (50, 20), "the amounts in InsufficientFunds")
        }
        other => panic!("expected InsufficientFunds, got {other:?}"),
    }
    assert_eq!((a["noor"], a["sam"]), (20, 0), "balances after a refused transfer");
}

/// Missing and same accounts
#[test]
fn case_03() {
    let mut a = accounts();
    assert_eq!(transfer(&mut a, "noor", "zed", 1), Err(TransferError::AccountNotFound("zed".into())), "sending to zed");
    assert_eq!(transfer(&mut a, "zed", "sam", 1), Err(TransferError::AccountNotFound("zed".into())), "sending from zed");
    assert_eq!(transfer(&mut a, "noor", "noor", 1), Err(TransferError::SameAccount), "sending to yourself");
}

/// Messages
#[test]
fn case_04() {
    assert_eq!(TransferError::InsufficientFunds { needed: 50, available: 20 }.to_string(), "need 50, have 20", "InsufficientFunds displayed");
    assert_eq!(TransferError::AccountNotFound("zed".into()).to_string(), "no account zed", "AccountNotFound displayed");
    assert_eq!(TransferError::SameAccount.to_string(), "cannot transfer to the same account", "SameAccount displayed");
    let boxed: Box<dyn std::error::Error> = Box::new(TransferError::SameAccount);
    assert_eq!(boxed.to_string(), "cannot transfer to the same account", "a TransferError in a Box<dyn Error>");
}
