# Test organisation

Unit tests next to the code in a cfg(test) module, testing private functions, integration tests in the tests folder, shared helpers in tests/common/mod.rs, and why binaries need a library to be integration tested.

## Idea

Rust projects use two kinds of tests. **Unit tests** sit next to the code they test, inside a `#[cfg(test)] mod tests` in the same file. Because a child module can see its parent's private items, unit tests can test **private functions** too, which is handy for tricky internal helpers.

**Integration tests** live in the `tests/` folder at the top of the package, one crate per file. They use your library exactly as an outside user would: only its **public API**, imported by the package name (`use mylib::parse;`). No `#[cfg(test)]` is needed; Cargo compiles them only for `cargo test`. They catch problems unit tests miss: a function you forgot to make public, or modules that work alone but not together.

Shared setup code for integration tests goes in **`tests/common/mod.rs`** (not `tests/common.rs`, which Cargo would treat as a test file of its own) and is pulled in with `mod common;`. Binary crates cannot be tested this way, because a binary exposes no API, which is another reason to keep logic in `src/lib.rs` with a thin `src/main.rs`. `cargo test --test name` runs one integration test file.

## How

- Unit tests: `#[cfg(test)] mod tests { use super::*; }` in each source file; may test private items.
- Integration tests: `tests/*.rs`, each a separate crate using only the public API.
- Shared helpers: `tests/common/mod.rs`, included with `mod common;`.
- Logic in `lib.rs` so integration tests can reach it.
- `cargo test --lib` (unit only), `cargo test --test api` (one file).

## Common mistakes

**Putting helpers in `tests/common.rs`.** Cargo runs it as a test crate. Use `tests/common/mod.rs`.

**Logic in `main.rs`.** Integration tests cannot reach a binary. Move it to `lib.rs`.

**Only unit tests.** Integration tests verify the public API works as a whole.

## Key points

- Unit tests live beside the code and may test private items.
- Integration tests in `tests/` use only the public API, as users do.
- Shared integration helpers go in `tests/common/mod.rs`.
- Keep logic in the library so both kinds of test can reach it.
