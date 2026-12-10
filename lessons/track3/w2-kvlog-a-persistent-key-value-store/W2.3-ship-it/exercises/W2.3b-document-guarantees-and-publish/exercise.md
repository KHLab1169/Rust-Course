# Document guarantees and publish

Write the README with usage, guarantees (what survives a crash, with and without sync), limits (single process, keys in memory), the benchmark table, and publish the library to crates.io under a unique name. Draft the CV bullets.

## Hints

- Be explicit that two processes must not open the same file at once, or add a lock file.
- Link DESIGN.md from the README.
- Run cargo publish --dry-run first.

## Explanation

Clear guarantees and limits show engineering maturity, and they are what a reviewer reads first to decide whether to trust a storage library.

## Checklist

- Write the README with usage, guarantees (what survives a crash, with and without sync), limits (single process, keys in memory), the benchmark table, and publish the library to crates.io under a unique name
- Draft the CV bullets
- You could explain each point out loud to someone else
