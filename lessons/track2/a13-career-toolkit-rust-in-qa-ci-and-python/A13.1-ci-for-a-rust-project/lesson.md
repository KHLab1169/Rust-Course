# CI for a Rust project

Build the GitHub Actions pipeline Rust teams expect: formatting, clippy with warnings as errors, tests on several platforms, caching, a minimum supported Rust version, dependency audits and coverage, and make the checks required before merging.

## Idea

Continuous integration (CI) runs the same checks on every push and pull request, so a mistake is caught minutes after it's made instead of weeks later. For Rust, employers expect a recognisable set: **cargo fmt --check** (layout), **cargo clippy -- -D warnings** (lints, with warnings treated as errors), and **cargo test** on each platform you support. A red check on a pull request is the cheapest bug report there is.

Speed matters, because a slow pipeline gets ignored. **Swatinem/rust-cache** keeps compiled dependencies between runs, a **matrix** runs the test job on Linux, macOS and Windows in parallel, and `needs:` lets the cheap checks fail fast before the expensive ones start. A **minimum supported Rust version** (MSRV) job proves the crate still builds on the oldest compiler you promise, and **cargo audit** or **cargo deny** flags dependencies with known security advisories.

A pipeline only protects the main branch if its checks are **required**: in the repository's branch protection settings, mark the jobs as required status checks so nothing merges red.

## How

- Steps: `actions/checkout`, `dtolnay/rust-toolchain@stable` (with `components: clippy, rustfmt`), `Swatinem/rust-cache@v2`.
- Quality gate: `cargo fmt --all --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-features`.
- `strategy.matrix.os` for platforms; `fail-fast: false` so every platform reports.
- Extra jobs worth adding: MSRV (`rust-version` in Cargo.toml), `cargo audit`, coverage with `cargo llvm-cov`.
- Make the jobs required in branch protection.

## Common mistakes

**Running `cargo clippy` without `-D warnings`.** Warnings print, the job still passes, and they pile up.

**Testing on one platform only.** Path separators, line endings and file locking differ on Windows.

**No cache.** Every run recompiles every dependency, and a 2-minute pipeline becomes 12.

**Checks that aren't required.** A red pipeline that can still be merged protects nothing.

## Key points

- The Rust quality bar: fmt --check, clippy -D warnings, tests on each platform.
- Cache dependencies; let cheap jobs fail first.
- Add MSRV, audit and coverage jobs as the project grows.
- Make the checks required before merging.
