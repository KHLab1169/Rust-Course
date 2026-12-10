# Examples for A6.2

## Worked example: A Cargo.toml with features

A version like "1" accepts any compatible release, and Cargo.lock pins the exact one; cargo update moves within the allowed range. Features must be additive, enabling one should never break another, because Cargo unifies features across the whole dependency graph.

## Example 1: A Cargo.toml with features and dependency kinds

`chrono` is used with its default features turned off and only `clock` enabled, a common way to slim a dependency. `serde`, `serde_json` and `csv` are optional and appear only when a feature asks for them, and both `json` and `csv` can be on at once because features are additive. Dev-dependencies never reach users of the crate.

## Example 2: Code that compiles differently per feature

Built without features (as here), the plain-text `render` was compiled and the JSON version did not exist in the binary at all. With `--features json`, the other function would be compiled instead. `cfg!(...)` gives the same information as a boolean for ordinary `if` logic.
