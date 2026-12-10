# Examples for 16.3

## Worked example: Ten threads, one counter

Arc is the thread-safe version of Rc, using atomic operations for its count. lock returns a Result because a thread that panicked while holding the lock leaves it poisoned. Keep lock scopes short, and always take several locks in the same order to avoid deadlocks.

## Example 1: Ten threads, one counter, and a shared log

Every increment happened under the lock, so all 10,000 were counted, which a plain shared integer could not guarantee. Each guard was a temporary dropped at the end of its statement, keeping critical sections tiny. After all threads were joined, only `main`'s Arc remained.

## Example 2: A poisoned lock after a panic

The worker panicked while holding the lock, after changing the balance but before finishing its work. The Mutex became poisoned, so the next `lock()` returned an error, warning that the data may be in a half-updated state (here 70). `into_inner` still gives access when you decide the data is usable.
