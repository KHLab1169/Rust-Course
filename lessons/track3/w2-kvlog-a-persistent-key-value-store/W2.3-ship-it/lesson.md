# Ship it

Wrap the engine in a clap CLI (set, get, rm, compact, stats), benchmark writes and reads with criterion, document guarantees and limits, and publish the crate.

## Idea

A storage engine becomes a product with a **command-line client** and honest documentation. The CLI uses clap subcommands (`set`, `get`, `rm`, `compact`, `stats`) and conventional behaviour: values print to stdout, errors to stderr, a missing key exits with code 1 so scripts can test for it (`if kvlog get user:1 >/dev/null; then ...`), and `stats` reports keys, file size, stale bytes and whether compaction is recommended.

**Benchmarks** with criterion measure what users care about: writes per second (with and without `sync_data` per write, which can differ by a factor of a hundred or more), random reads, and open time for a large log. Publish the numbers with the hardware they were measured on.

**Document the guarantees and limits** plainly: single process only (no file locking yet, so two writers would corrupt the log), the index must fit in memory, durability depends on the sync setting, keys and values up to 4 GB each. Then publish: fill in Cargo.toml metadata (description, license, repository, keywords), run `cargo publish --dry-run` to check the package, and `cargo publish`. A crate on crates.io with docs on docs.rs is a strong portfolio signal.

## How

- clap subcommands; stdout for values, stderr for messages, exit 1 for missing keys.
- `stats` reports size, live keys, stale bytes and a compaction hint.
- criterion benchmarks for writes (synced and not), reads and open time.
- README: guarantees, limits, benchmark results with hardware.
- Cargo metadata, `cargo publish --dry-run`, then `cargo publish`.

## Common mistakes

**Printing errors to stdout.** Scripts capture stdout; send messages to stderr.

**Hiding limits.** Say clearly that the store is single-process and needs the index in RAM.

**Benchmark numbers without context.** State the hardware and whether writes were synced.

## Key points

- A clap CLI with stdout/stderr discipline and exit codes.
- `stats` exposes the engine's health.
- criterion quantifies the cost of durability.
- Document guarantees and limits; publish after a dry run.
