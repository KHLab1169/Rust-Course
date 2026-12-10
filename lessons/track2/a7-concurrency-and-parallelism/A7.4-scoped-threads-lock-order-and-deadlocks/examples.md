# Examples for A7.4

## Worked example: One job, three ways: scoped threads, a channel and a lock

Scoped threads borrow `readings` directly, so no Arc is needed. The channel version suits work that produces results at different times; the Mutex version is the shortest, but its threads take turns on the lock. All three give the same numbers.

## Example 1: Transfers in both directions without deadlock

Both threads lock the account with the smaller id first, so the program always finishes, even with a sleep between the two locks to give a deadlock every chance. Change the first line of `transfer` to `let (first, second) = (from, to);` and run it: it usually hangs, because each thread holds one lock and waits for the other.
