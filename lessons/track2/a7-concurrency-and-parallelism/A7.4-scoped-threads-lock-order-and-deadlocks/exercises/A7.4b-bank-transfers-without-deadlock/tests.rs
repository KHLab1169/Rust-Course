//! Hidden tests for exercise A7.4b, "Bank transfers without deadlock".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

/// A simple transfer
#[test]
fn case_01() {
    let bank = Bank::new(&[100, 50]);
    assert_eq!(bank.transfer(0, 1, 30), Ok(()));
    assert_eq!((bank.balance(0), bank.balance(1)), (Some(70), Some(80)));
    assert_eq!(bank.transfer(1, 0, 80), Ok(()), "the whole balance can be sent");
    assert_eq!((bank.balance(0), bank.balance(1)), (Some(150), Some(0)));
    assert_eq!(bank.total(), 150);
}

/// Errors change nothing
#[test]
fn case_02() {
    let bank = Bank::new(&[10, 20]);
    assert_eq!(bank.transfer(0, 1, 11), Err(TransferError::InsufficientFunds));
    assert_eq!(bank.transfer(1, 1, 5), Err(TransferError::SameAccount));
    assert_eq!(bank.transfer(0, 7, 5), Err(TransferError::NoSuchAccount));
    assert_eq!(bank.transfer(9, 0, 5), Err(TransferError::NoSuchAccount));
    assert_eq!((bank.balance(0), bank.balance(1)), (Some(10), Some(20)));
    assert_eq!(bank.balance(2), None);
}

/// Opposite transfers at the same time finish
#[test]
fn case_03() {
    let bank = Bank::new(&[1_000, 1_000, 1_000]);
    std::thread::scope(|s| {
        for (from, to) in [(0, 1), (1, 0), (1, 2), (2, 1), (2, 0), (0, 2)] {
            let bank = &bank;
            s.spawn(move || {
                for _ in 0..20_000 {
                    let _ = bank.transfer(from, to, 3);
                }
            });
        }
    });
    assert_eq!(bank.total(), 3_000, "money is never created or lost");
}

/// The smaller id is locked first
#[test]
fn case_04() {
    let src = include_str!("exercise.rs");
    let body = src.split("fn transfer").nth(1).unwrap_or("").split("mod grader_tests").next().unwrap_or("");
    assert!(body.contains("min(") || body.contains("< to") || body.contains("< from") || body.contains("> to") || body.contains("> from"), "pick the lock order by comparing the ids");
}
