# Packages and crates

The difference between a package, a binary crate and a library crate, the crate root files src/main.rs and src/lib.rs, and extra binaries in src/bin.

## Idea

Rust code is organised in three layers. A **crate** is the smallest unit the compiler builds: either a **binary crate** (a program with a `main` function) or a **library crate** (code for other crates to use, with no `main`). Each crate has a **crate root**, the source file the compiler starts from: `src/main.rs` for the binary and `src/lib.rs` for the library. A **package** is what `cargo new` creates: a folder with a `Cargo.toml` that describes how to build one or more crates.

The rules are simple. A package can contain at most **one library** crate and any number of **binary** crates. Cargo finds them by convention, no configuration needed: `src/lib.rs` makes the library (named after the package), `src/main.rs` makes a binary with the package's name, and every file in `src/bin/` becomes an additional binary named after the file.

The common professional layout is a **library plus a thin binary**: almost all the logic lives in `src/lib.rs` (and its modules), and `src/main.rs` only parses arguments and calls the library. The library is then easy to test, reuse and document, and the binary refers to it by the package name (`use my_package::run;`) exactly as an outside crate would.

## How

- Binary crate root: `src/main.rs`; library crate root: `src/lib.rs`.
- Extra binaries: `src/bin/name.rs`, run with `cargo run --bin name`.
- One library, many binaries per package.
- The binary uses the library by the package name: `use package_name::item;`.
- Keep logic in the library; keep `main.rs` thin.

## Common mistakes

**All the logic in `main.rs`.** It cannot be unit-tested from integration tests or reused. Move it to `lib.rs`.

**Expecting two libraries in one package.** A package has at most one; use a workspace for more (lesson 14.3).

**Referring to the library as `crate::` from main.rs.** In the binary, the library is an external crate: use its package name.

## Key points

- Crates are compiled units: binaries have `main`, libraries do not.
- Crate roots: `src/main.rs`, `src/lib.rs`; extra binaries in `src/bin/`.
- A package has at most one library and any number of binaries.
- Put logic in the library and keep the binary thin.
