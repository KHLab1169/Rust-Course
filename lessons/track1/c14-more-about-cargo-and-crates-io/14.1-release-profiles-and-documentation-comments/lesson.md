# Release profiles and documentation comments

The dev and release profiles and opt-level, doc comments with three slashes, sections like Examples, Panics and Errors, documentation tests, and crate-level docs with //!.

## Idea

Cargo builds with **profiles**: predefined sets of compiler settings. `dev` (used by `cargo build` and `cargo run`) compiles fast with no optimisation (`opt-level = 0`) and full debug info, ideal while writing code. `release` (`cargo build --release`) optimises heavily (`opt-level = 3`), takes longer to compile and produces much faster programs, so it is what you ship and benchmark. Override settings in `Cargo.toml` under `[profile.dev]` or `[profile.release]`: for example `opt-level = 1` in dev for faster tests, or `lto = true` and `codegen-units = 1` in release for a little more speed.

Rust has special comments for **documentation**. `///` documents the item that follows (function, struct, method) using **Markdown**, and `//!` documents the enclosing item, usually the crate or module at the top of `lib.rs`. `cargo doc --open` turns them into an HTML site like the standard library's, including your dependencies' docs.

By convention, doc comments use **sections**: `# Examples` (the most important), `# Panics` (when the function panics), `# Errors` (what errors a `Result` can contain and why), and `# Safety` (for `unsafe` functions). Code blocks inside doc comments are **doc tests**: `cargo test` compiles and runs them, so examples in documentation are guaranteed to stay correct.

## How

- Profiles: `dev` (fast compile) and `release` (fast program); customise in `[profile.*]`.
- `///` for the next item, `//!` for the enclosing crate or module; Markdown inside.
- Sections: `# Examples`, `# Panics`, `# Errors`, `# Safety`.
- Code blocks in docs are compiled and run by `cargo test` (doc tests).
- `cargo doc --open` builds and opens the HTML docs.

## Common mistakes

**Benchmarking or shipping debug builds.** They can be many times slower. Use `--release`.

**Docs without examples.** Examples are what readers look for first, and doc tests keep them honest.

**Undocumented panics and errors.** Callers need the `# Panics` and `# Errors` sections to use the function safely.

## Key points

- `dev` profile for fast builds, `release` for fast programs; tune in `[profile.*]`.
- `///` and `//!` doc comments are Markdown, rendered by `cargo doc`.
- Use Examples, Panics, Errors and Safety sections.
- Code in doc comments runs as doc tests.
