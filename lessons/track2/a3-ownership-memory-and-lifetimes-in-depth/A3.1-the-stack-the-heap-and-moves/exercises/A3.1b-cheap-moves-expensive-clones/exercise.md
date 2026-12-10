# Cheap moves, expensive clones

Time moving a Vec of ten million u64 into a function versus cloning it, in a release build, and explain the difference.

## Hints

- let v: Vec<u64> = (0..10_000_000).collect();
- A function taking Vec<u64> by value receives a move.
- Use std::hint::black_box so the optimiser keeps the work.

## Explanation

The clone copies 80 MB of heap data, while the move copies three machine words. That is why Rust APIs pass ownership freely and why reaching for clone everywhere has a real cost.

## Checklist

- Time moving a Vec of ten million u64 into a function versus cloning it, in a release build, and explain the difference
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
