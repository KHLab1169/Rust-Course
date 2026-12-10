# Recap: Foundations, fast review

## Summary

- Rust offers memory safety without garbage collection, high performance and compile-time data race prevention.
- A professional setup uses rust-analyzer in the editor, cargo fmt, cargo clippy and cargo test, ideally in CI.
- Vec works as a stack; peekable iterators simplify scanning text.
- Enums with Box model trees, and matching on tuples models state machines.

## Functions

| Call | What it does |
| --- | --- |
| cargo fmt | Format the project. |
| cargo clippy -- -D warnings | Lint and fail on any warning. |
| iter.peekable() / it.peek() | Look ahead without consuming. |
| match (state, event) | Handle every combination explicitly. |

## Next

A02 tours the standard collections, including the ones Track 1 did not cover.
