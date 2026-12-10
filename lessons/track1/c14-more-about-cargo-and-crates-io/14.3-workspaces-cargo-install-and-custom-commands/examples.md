# Examples for 14.3

## Worked example: A workspace with an app and a library

All members share one lock file, so they always agree on dependency versions, and one target folder, so shared dependencies compile once. Any program on your PATH named cargo-xyz can be run as cargo xyz, which is how tools like cargo-watch and cargo-edit work.

## Example 1: A workspace with an app and a library

The root manifest lists the members and shares the version and edition through `[workspace.package]`. `adder` depends on its sibling by path. There is a single `Cargo.lock` and a single `target/` at the root, and `-p adder` chose which member to run.

## Example 2: Code shared between members, as one program sees it

Modules stand in for workspace members here so the example runs as one file, but the relationships are the same: one library builds on another and the binary uses both. In a real workspace, each would be its own package depending on the others by path, all compiled into the shared `target/` folder.
