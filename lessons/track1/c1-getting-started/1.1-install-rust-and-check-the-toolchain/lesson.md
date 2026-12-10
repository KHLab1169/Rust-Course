# Install Rust and check the toolchain

Install Rust with rustup, check the versions of rustc and cargo, update the toolchain, and open the documentation that ships with it, even offline.

## Idea

Rust is installed and managed with **rustup**, the official toolchain installer. One command installs three things: `rustc`, the compiler that turns `.rs` source files into native programs; `cargo`, the build tool and package manager you will use every day; and the standard library with its documentation. rustup also keeps several **toolchains** side by side (stable, beta, nightly, or a pinned version for one project) and updates them with `rustup update`.

Rust releases a new stable version every six weeks. Updates are backwards compatible: code that compiled last year still compiles. Larger language changes are grouped into **editions** (2015, 2018, 2021, 2024) that each crate opts into in its `Cargo.toml`, so the language can evolve without breaking old code. New projects use the latest edition.

Two more pieces complete the setup. **rust-analyzer**, the language server, gives your editor completion, inline types and instant errors; install it as your editor's Rust extension. And `rustup doc` opens the standard library documentation and the Rust Book **offline**, which is handy when you are on a train or the website is slow.

## How

- Install: the command from rustup.rs (macOS/Linux) or rustup-init.exe (Windows).
- Check: `rustc --version`, `cargo --version`, `rustup show`.
- Update: `rustup update`; pin a project with a `rust-toolchain.toml` file.
- Add tools: `rustup component add clippy rustfmt`.
- Offline docs: `rustup doc` (or `rustup doc --book`, `rustup doc --std`).
- Editor: install the rust-analyzer extension.

## Common mistakes

**Installing Rust from an old system package.** It is often months out of date. Use rustup.

**Forgetting rust-analyzer.** Coding Rust without inline errors and types is much harder than it needs to be.

**Mixing toolchains by accident.** If a project needs a specific version, pin it with `rust-toolchain.toml`.

## Key points

- rustup installs and updates rustc, cargo and the standard library.
- Stable releases every six weeks; editions bundle larger changes.
- rust-analyzer gives your editor completion and instant errors.
- `rustup doc` opens the docs and the Book offline.
