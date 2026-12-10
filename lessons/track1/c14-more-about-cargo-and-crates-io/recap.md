# Recap: More about Cargo and crates.io

## Summary

- Profiles configure builds; dev is the default and release enables optimisations; tune them in Cargo.toml.
- /// documents the next item, //! the enclosing crate or module; cargo doc builds HTML and examples run as tests.
- pub use flattens your public API without changing the internal layout.
- Publishing needs metadata, is permanent, and versions can only be yanked.
- Workspaces share one lock file and target folder; members depend on each other by path.
- cargo install installs binaries; cargo-xyz programs extend cargo with new subcommands.

## Functions

| Call | What it does |
| --- | --- |
| [profile.release] opt-level = 3 | Configure the release build. |
| /// # Examples | Document an item with a tested example. |
| cargo doc --open | Build and open documentation. |
| cargo publish --dry-run | Check a crate is ready to publish. |
| cargo yank --vers 1.0.1 | Stop new use of a published version. |
| [workspace] members = [...] | Group crates in a workspace. |
| cargo run -p name | Run one member of a workspace. |
| cargo install name | Install a binary crate. |

## Next

Chapter 15 introduces smart pointers, Box, Rc and RefCell, and the traits that make them work.
