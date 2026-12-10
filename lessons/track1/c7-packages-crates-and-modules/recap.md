# Recap: Packages, crates and modules

## Summary

- A package (one Cargo.toml) contains crates; src/main.rs and src/lib.rs are crate roots.
- mod creates modules that form a tree; items are private (visible only inside their module and its children) unless marked pub.
- Paths can be absolute (crate::...) or relative (self, super); use brings them into scope.
- pub use re-exports items so the public API can differ from the internal layout.
- mod name; loads the module body from name.rs (or name/mod.rs) next to the parent file.

## Functions

| Call | What it does |
| --- | --- |
| mod name { ... } | Define a module inline. |
| mod name; | Load a module from name.rs. |
| pub fn / pub struct / pub mod | Make an item visible outside its module. |
| crate::a::b | Absolute path from the crate root. |
| super::item | Path through the parent module. |
| use a::b::{C, D as E}; | Bring several names into scope, renaming one. |
| pub use inner::thing; | Re-export a name. |

## Next

Chapter 8 covers the collections you will use in almost every program, vectors, strings and hash maps.
