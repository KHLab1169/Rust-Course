# Clippy clean-up

Run cargo clippy on your minigrep project from Chapter 12 and fix every warning. Then add a CI-style command that fails on warnings.

## Hints

- cargo clippy -- -D warnings turns warnings into errors.
- Common findings are needless_return, redundant_clone and manual loops that could be iterators.
- cargo clippy --fix applies the safe suggestions automatically.

## Explanation

Clippy has hundreds of lints grouped by category (correctness, style, complexity, perf). Treating warnings as errors in CI keeps a codebase clean as it grows.

## Checklist

- Run cargo clippy on your minigrep project from Chapter 12 and fix every warning
- Then add a CI-style command that fails on warnings
- You could explain each point out loud to someone else
