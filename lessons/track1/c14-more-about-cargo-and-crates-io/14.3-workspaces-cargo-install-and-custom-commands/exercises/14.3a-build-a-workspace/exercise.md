# Build a workspace

Create a workspace with a library crate textstats and a binary crate wc-cli that prints word and character counts of a file using the library.

## Hints

- Create the top Cargo.toml by hand with [workspace] and members.
- Run cargo new wc-cli and cargo new textstats --lib inside the folder.
- wc-cli's Cargo.toml needs textstats = { path = "../textstats" }.

## Explanation

Workspaces are how larger Rust projects such as web services split into an API crate, a core library and tooling, while still building with one command.

## Checklist

- Create a workspace with a library crate textstats and a binary crate wc-cli that prints word and character counts of a file using the library
- You could explain each point out loud to someone else
