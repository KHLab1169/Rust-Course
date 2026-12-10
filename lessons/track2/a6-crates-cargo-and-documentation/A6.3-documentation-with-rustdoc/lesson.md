# Documentation with rustdoc

Intra-doc links, doc tests that use the ? operator, hidden setup lines, documenting errors and panics, #![warn(missing_docs)], and README examples tested as doc tests.

## Idea

**rustdoc** turns doc comments into documentation, and good docs are part of a professional crate. Beyond the basics (`///` for items, `//!` for modules and the crate, Markdown, sections like `# Examples`, `# Errors`, `# Panics`, `# Safety`), a few features make docs much better.

**Intra-doc links** reference other items by path: `[`Config`]`, `[`Client::send`]` or `[`std::io::Error`]` become links checked at build time, so they never go stale. **Doc tests** run every code block as a test; to keep examples realistic, use the `?` operator (end the block with `Ok::<(), Box<dyn std::error::Error>>(())`), and hide setup lines from the rendered page by starting them with `# ` (they still run). Code-block annotations change behaviour: `no_run` (compile but don't run, for network examples), `should_panic`, `compile_fail` (demonstrate a mistake), `ignore`.

At the crate root, **`#![warn(missing_docs)]`** makes every undocumented public item a warning, a cheap way to keep coverage complete. `cargo doc --open` builds the site locally; publishing to crates.io builds it automatically on **docs.rs**. A crate-level `//!` comment with a short overview and a quick-start example is the most-read page of any library.

## How

- Intra-doc links: `[`Type`]`, `[`Type::method`]`, `[`crate::module`]`.
- Doc tests with `?`: end with `Ok::<(), Box<dyn std::error::Error>>(())`.
- Hide setup lines with a leading `# `.
- Annotations: `no_run`, `should_panic`, `compile_fail`, `ignore`.
- `#![warn(missing_docs)]`; crate overview in `//!` at the top of lib.rs.

## Common mistakes

**Examples that are never tested.** Code blocks run as doc tests; keep them compiling.

**Plain-text item names in docs.** Use intra-doc links so they stay correct.

**Noisy setup in examples.** Hide it with `# ` lines.

## Key points

- Intra-doc links are checked references to other items.
- Doc tests run every example; use `?` with a hidden `Ok(())` line.
- `no_run`, `should_panic`, `compile_fail` annotate special examples.
- `#![warn(missing_docs)]` and a crate overview keep docs complete.
