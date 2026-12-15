# A bank transfer error

Write Display for TransferError and a transfer function that returns it, so callers can match on InsufficientFunds and read the amounts.

Specification:
- enum TransferError { InsufficientFunds { needed: u64, available: u64 }, AccountNotFound(String), SameAccount } and its empty std::error::Error impl are written for you.
- Display shows "need N, have M" for InsufficientFunds, "no account ID" for AccountNotFound, and "cannot transfer to the same account" for SameAccount.
- fn transfer(accts: &mut HashMap<String, u64>, from: &str, to: &str, amount: u64) -> Result<(), TransferError> moves amount from one balance to the other.
- It checks, in this order: from and to are the same (SameAccount); to doesn't exist, then from doesn't exist (AccountNotFound with that id); from has less than amount (InsufficientFunds with the amount and the balance).
- When it returns an error, no balance has changed.

Examples:
- With noor at 20 and sam at 0, transfer(&mut a, "noor", "sam", 50) is Err(InsufficientFunds { needed: 50, available: 20 }), which displays as "need 50, have 20".

Edge cases: moving exactly the whole balance is allowed. A transfer of 0 between two accounts succeeds and changes nothing.

## Hints

- Struct-like variants carry named data: TransferError::InsufficientFunds { needed: amount, available: bal }.
- In Display, match self and write! each sentence.
- accts.get(from).ok_or_else(|| TransferError::AccountNotFound(from.into()))? reads a balance or returns the error.

## Explanation

A UI can turn InsufficientFunds into "top up 30 dollars" because the numbers are data, not text buried in a message. That is the main advantage of typed errors over strings.
