# Bank transfers without deadlock

Each account has its own Mutex, so transfers between different accounts can run at the same time. A transfer must hold both accounts' locks at once, and that is where deadlocks come from: thread 1 locks A then waits for B while thread 2 locks B then waits for A.

Specification:
- Bank::new(balances) makes one account per balance; account ids are indexes.
- balance(id) returns Some(balance), or None for an unknown id. total() is the sum of all balances.
- transfer(from, to, amount) moves amount from one account to the other and returns Ok(()). Errors, checked in this order: TransferError::SameAccount if from == to, NoSuchAccount if either id is unknown, InsufficientFunds if from holds less than amount (then nothing changes).
- Always lock the account with the smaller id first, whichever direction the money goes. Two threads moving money back and forth between the same two accounts must never deadlock.

Example: Bank::new(&[100, 50]); transfer(0, 1, 30) is Ok(()), then balances are 70 and 80.

## Hints

- Check the errors before taking any lock: from == to first (locking the same Mutex twice deadlocks), then both ids against self.accounts.len().
- let (low, high) = (from.min(to), from.max(to)); lock low, then high.
- Then decide which guard is the source: if from == low it is the first guard, otherwise the second. Compare with amount before changing anything.

## Explanation

Deadlock needs four things at once; the one that is easiest to remove is circular waiting, and a single global lock order removes it: if every thread takes locks in increasing id order, no cycle of waiting threads can form. Databases do the same with row locks, and the same rule applies to any code that takes two locks. Other options are a single lock around everything (simple but serialises all transfers), try_lock with back-off, or a message-passing design where one thread owns the accounts. The stress test starts six threads moving money in opposite directions; a version that locks `from` first usually hangs within a few hundred transfers.
