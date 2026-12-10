# Ship it

Wire the CLI with clap, print human and JSON reports, add a GitHub Actions workflow running fmt, clippy and tests, and publish a release with binaries.

## Idea

"Shipping" turns working code into a tool other people can install and trust. Three pieces matter. **The interface**: wire the clap struct to the core, print a readable **human report** by default and a **machine-readable JSON report** with `--json`, so the tool fits both terminals and CI pipelines. Use distinct **exit codes** (0 success, 1 thresholds missed, 2 usage error) so scripts can react.

**Continuous integration**: a GitHub Actions workflow that runs `cargo fmt --check`, `cargo clippy -- -D warnings` and `cargo test` on every push and pull request, on Linux, macOS and Windows, catches regressions before users do. Caching (`Swatinem/rust-cache`) keeps it fast.

**Releases**: tag a version (`git tag v0.1.0 && git push --tags`) and let a workflow build binaries for each platform and attach them to a GitHub Release, so users without Rust can download and run the tool; `cargo install --git ...` or publishing to crates.io serves Rust users. A README with an example command, a sample report, and an honest "limitations" section completes the portfolio piece: it shows you can deliver, not just code.

## How

- Human report by default, `--json` for machines; exit codes for scripts.
- Optional thresholds: `--max-p99 300ms` fails the run (exit 1) when missed.
- CI: fmt, clippy with `-D warnings`, tests, on three OSes, with caching.
- Release on tags: build per-platform binaries and attach them to a GitHub Release.
- README: install, usage, sample output, limitations.

## Common mistakes

**Only a human-readable report.** CI can't parse it; offer `--json`.

**Exit code 0 when thresholds fail.** Pipelines need a non-zero code to stop.

**Releases that require a Rust toolchain.** Attach prebuilt binaries for each platform.

## Key points

- Human and JSON reports from one struct; meaningful exit codes.
- CI runs fmt, clippy and tests on every change.
- Tagged releases publish binaries for each platform.
- A clear README turns the project into a portfolio piece.
