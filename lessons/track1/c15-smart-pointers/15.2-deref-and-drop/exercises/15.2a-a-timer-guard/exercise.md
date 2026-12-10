# A timer guard

Write struct Timer { label: &'static str, start: Instant } whose Drop prints how long it lived. Use it to time a block of work by just creating it at the top of the block.

## Hints

- std::time::Instant::now() records the start.
- In drop: println!("{} took {:?}", self.label, self.start.elapsed());
- Bind it with let _t = Timer { ... }; because let _ = ... drops it immediately.

## Explanation

This is the RAII guard pattern, also used by MutexGuard and file handles. Watch the difference between let _t (lives to the end of the block) and let _ (dropped on the spot), a classic gotcha.

## Checklist

- Write struct Timer { label: &'static str, start: Instant } whose Drop prints how long it lived
- Use it to time a block of work by just creating it at the top of the block
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
