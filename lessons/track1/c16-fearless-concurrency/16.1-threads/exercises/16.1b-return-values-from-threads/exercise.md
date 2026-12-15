# Return values from threads

Write squares(n), which spawns one thread per index from 0 to n - 1. Each thread sleeps a little and returns the square of its index; collect the JoinHandles and return the results in index order.

Specification:
- fn squares(n: u64) -> Vec<u64> spawns n threads with thread::spawn. Thread i sleeps (n - i) * 10 milliseconds, then returns i * i.
- Join the handles in the order they were made, and return the results in that order.
- main prints squares(5).

Examples:
- squares(5) returns vec![0, 1, 4, 9, 16], even though the last thread finishes first.

Edge cases: squares(0) returns an empty Vec and spawns nothing.

## Hints

- Each closure needs move so it owns its i (and n).
- Store the handles in a Vec<thread::JoinHandle<u64>>.
- Joining in order gives results in order, whichever thread finished first.

## Explanation

Later threads sleep less so they finish first, but joining in order still produces [0, 1, 4, 9, 16]. join returns Err if the thread panicked, which is why unwrap is needed.
