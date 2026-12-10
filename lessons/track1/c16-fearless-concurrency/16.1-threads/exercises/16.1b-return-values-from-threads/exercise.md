# Return values from threads

Spawn five threads with thread::spawn that each compute the square of their index after sleeping a little, collect the JoinHandles, and print the results in index order.

## Hints

- Each closure needs move so it owns its i.
- Store handles in a Vec<thread::JoinHandle<u64>>.
- Joining in order gives results in order, regardless of which finished first.

## Explanation

Later threads sleep less so they finish first, but joining in order still produces [0, 1, 4, 9, 16]. join returns Err if the thread panicked, which is why unwrap is needed.

## Checklist

- Spawn five threads with thread::spawn that each compute the square of their index after sleeping a little, collect the JoinHandles, and print the results in index order
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
