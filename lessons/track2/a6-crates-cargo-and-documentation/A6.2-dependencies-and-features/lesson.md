# Dependencies and features

Semantic version requirements, cargo update and cargo tree, dev-dependencies and optional dependencies, defining your own features, and checking for vulnerabilities with cargo audit.

## Idea

Dependencies are declared with **semantic version requirements**. `serde = "1.0"` (the same as `^1.0`) means "any compatible version": at least 1.0.0 and below 2.0.0; for 0.x crates the minor number is the breaking one, so `"0.4"` means below 0.5.0. Other forms: `"~1.2"` (patch updates only), `"=1.2.3"` (exactly), `">=1.2, <1.5"`. Cargo picks the newest matching versions and records them in `Cargo.lock`; **`cargo update`** moves to newer compatible versions on purpose, `cargo update -p serde` for one crate. **`cargo tree`** shows the dependency graph, and `cargo tree -d` finds crates compiled in two versions (a common source of bloat).

Dependency kinds: **`[dev-dependencies]`** are used only by tests, examples and benchmarks (proptest, criterion); **`[build-dependencies]`** by build scripts. **Optional dependencies** (`optional = true`) are compiled only when a feature enables them.

**Features** are named switches for conditional compilation. `[features] default = ["json"]` and `json = ["dep:serde_json"]` define them; code uses `#[cfg(feature = "json")]`. Features must be **additive**: enabling one must never break code that worked without it, because Cargo unifies features across the whole dependency graph. Users opt out with `default-features = false` and pick what they need.

## How

- `"1.2"` = compatible (≥1.2.0, <2.0.0); `"0.4"` = ≥0.4.0, <0.5.0; `"=1.2.3"` exact.
- `cargo update` (all) / `cargo update -p name`; `cargo tree`, `cargo tree -d`.
- `[dev-dependencies]` for tests and benches; `[build-dependencies]` for build.rs.
- `optional = true` + `[features] x = ["dep:name"]`; `#[cfg(feature = "x")]` in code.
- Features are additive; `default-features = false` to slim down.

## Common mistakes

**Pinning exact versions (`=1.2.3`) by default.** It blocks compatible fixes and causes conflicts. Use ranges; the lock file pins.

**Non-additive features** ("feature A disables B"). Cargo unifies features; something will break.

**Test-only crates in `[dependencies]`.** Move them to `[dev-dependencies]`.

## Key points

- SemVer ranges in Cargo.toml; exact versions in Cargo.lock.
- `cargo update` and `cargo tree` manage and inspect dependencies.
- Dev, build and optional dependencies have distinct roles.
- Features toggle optional code and dependencies; keep them additive.
