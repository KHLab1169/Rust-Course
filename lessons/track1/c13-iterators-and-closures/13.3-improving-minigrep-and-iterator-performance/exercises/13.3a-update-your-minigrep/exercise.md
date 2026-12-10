# Update your minigrep

Apply both changes to your minigrep project, run cargo clippy, and fix anything it suggests.

## Hints

- In main, replace the collect with Config::build(env::args()).
- search and search_case_insensitive become one line each.
- rustup component add clippy if cargo clippy is missing.

## Explanation

Clippy is the official linter and catches hundreds of common slips, such as needless clones or a manual loop that could be an iterator. Running it regularly is a quick way to learn idiomatic Rust.

## Checklist

- Apply both changes to your minigrep project, run cargo clippy, and fix anything it suggests
- You could explain each point out loud to someone else
