# Workspaces, cargo install and custom commands

Group related crates in a workspace with one Cargo.lock and target folder, depend on sibling crates by path, install binaries with cargo install, and how cargo-something becomes cargo something.

## Idea

As a project grows into several related crates (a library, a command-line tool, a web server sharing the same core), a **workspace** keeps them together. A workspace is a folder with a top-level `Cargo.toml` containing a `[workspace]` section listing its **members**; each member is an ordinary package in its own folder. All members share **one `Cargo.lock`** (so they agree on dependency versions) and **one `target/` directory** (so shared dependencies are compiled once).

Members depend on each other **by path**: `adder` depends on `add_one = { path = "../add_one" }`. Commands run from the workspace root apply to everything (`cargo build`, `cargo test`), and `-p name` targets one member (`cargo run -p adder`, `cargo test -p add_one`). Common settings can be inherited: `[workspace.package]` for version and edition, `[workspace.dependencies]` for shared dependency versions that members reference with `serde.workspace = true`.

Two more Cargo features round out the picture. **`cargo install`** builds a binary crate from crates.io (or a path or git repository) and puts it in `~/.cargo/bin`, the standard way to install Rust tools like `ripgrep` or `cargo-watch`. And Cargo is **extensible**: any program named `cargo-something` on your PATH can be run as `cargo something`, which is how `cargo watch`, `cargo audit` and `cargo nextest` work.

## How

- Root `Cargo.toml`: `[workspace] members = ["adder", "add_one"]`, `resolver = "3"`.
- Path dependencies between members: `add_one = { path = "../add_one" }`.
- One `Cargo.lock` and `target/` for all members.
- `cargo build`, `cargo test` at the root; `-p name` for one member.
- `cargo install name` puts binaries in `~/.cargo/bin`; `cargo-xyz` binaries become `cargo xyz`.

## Common mistakes

**Separate repositories for tightly coupled crates.** Version drift and duplicate builds. Use a workspace.

**Different versions of the same dependency in each member.** Centralise them in `[workspace.dependencies]`.

**Committing `target/`.** It is shared build output; ignore it.

## Key points

- A workspace groups packages with one lock file and one target folder.
- Members depend on each other by path.
- `-p name` targets a member; shared settings live in `[workspace.*]`.
- `cargo install` installs binaries; `cargo-xyz` programs extend Cargo.
