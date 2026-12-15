# Spot the deadlock

Write two threads that lock Mutex A then B, and B then A, with a short sleep in between, and see the program hang. Fix it by making both threads lock in the same order.

## Hints

- Thread 1: let _a = a.lock(); sleep; let _b = b.lock();
- Thread 2 does the same but with b first.
- The fix is to make both threads take a first, then b.

## Explanation

Rust prevents data races, but not deadlocks, which are a logic problem. A consistent lock order is the standard cure; holding a single lock around both values is often even simpler.

## Checklist

- Write two threads that lock Mutex A then B, and B then A, with a short sleep in between, and see the program hang
- Before the fix it hangs, and you stopped it with Ctrl+C
- After the fix it finishes on every one of several runs
- Fix it by making both threads lock in the same order
- cargo build shows no warnings
- cargo clippy has nothing to report
