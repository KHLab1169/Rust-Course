# Examples for W2.3

## Worked example: The command-line client

Exit code 1 for a missing key mirrors tools like grep and makes the CLI scriptable. The library and the CLI are separate crates (or a lib plus a bin), so others can embed the store directly.

## Example 1: The CLI dispatching to a store, with script-friendly exit codes

Values went to stdout and "not found" messages to stderr with exit code 1, which is what lets shell scripts use the tool in conditions and pipes. After three writes to the same key most of the file was stale, so `stats` suggested compaction. Returning `(stdout, stderr, code)` from `run` keeps the dispatch testable; `main` would print them and return the exit code.

## Example 2: Benchmarks, a dry run and publishing

The benchmark makes the durability trade-off concrete: syncing every write costs about 200 times more than leaving it to the OS cache, which is why the store should let users choose. The dry run builds the packaged crate exactly as crates.io would, catching missing files or metadata before anything is published; publishing is permanent (versions can be yanked but not deleted).
