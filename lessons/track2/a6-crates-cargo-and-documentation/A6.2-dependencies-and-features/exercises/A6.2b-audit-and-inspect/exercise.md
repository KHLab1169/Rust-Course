# Audit and inspect

In one of your projects with dependencies, run cargo tree, cargo tree -d (duplicates) and cargo audit. Write down the deepest dependency chain and any advisory reported.

## Hints

- cargo tree -i some_crate shows who depends on some_crate.
- Duplicates appear when two crates need incompatible versions of a third.
- cargo audit checks Cargo.lock against the RustSec advisory database.

## Explanation

Knowing your dependency tree is part of shipping software responsibly. cargo audit (and cargo deny for licences and policies) are standard steps in a Rust CI pipeline.

## Checklist

- In one of your projects with dependencies, run cargo tree, cargo tree -d (duplicates) and cargo audit
- Write down the deepest dependency chain and any advisory reported
- You could explain each point out loud to someone else
