# Paths and the use keyword

Absolute paths from crate, relative paths, super, bringing names into scope with use and as, re-exporting with pub use, nested and glob imports, and using external crates.

## Idea

A **path** names an item in the module tree. An **absolute path** starts from the crate root with `crate::` (or from an external crate's name, like `std::`); a **relative path** starts from the current module, using `self::` (optional) or **`super::`** to go up to the parent. Choose absolute paths when code might move independently of what it uses, relative ones for tightly related modules; both are common.

Writing long paths everywhere is tiring, so **`use`** creates a shortcut in the current scope: `use std::collections::HashMap;`. The idiom is to bring **functions** in by their parent module (`use crate::util::files;` then `files::read(...)`), so a call shows where the function comes from, and to bring **structs, enums and traits** in by their full path (`use std::collections::HashMap;`). Rename on import with **`as`** when two names clash (`use std::fmt::Result as FmtResult;`). Group imports with braces and `self`: `use std::io::{self, Write};`.

**`pub use`** re-exports a name: it brings an item into scope and makes it public at the new location. Libraries use this to offer a simple, flat public API (`mylib::Config`) while keeping a deeper internal structure (`mylib::config::loader::Config`). External crates from Cargo.toml are available by name; `std` is always available.

## How

- `crate::a::b::f()` absolute; `super::f()` parent; `self::f()` current module.
- `use path::Item;` creates a shortcut for the current scope only.
- Functions: import the parent module; types and traits: import the item.
- `as` renames; `{self, A, B}` groups; `*` glob (mostly for preludes and tests).
- `pub use` re-exports to build a clean public API.

## Common mistakes

**Expecting `use` to apply inside child modules.** Each module has its own scope.

**Importing functions directly.** `read()` alone hides its origin; import the module and call `files::read()`.

**Exposing a deep internal structure.** Re-export the important types with `pub use`.

## Key points

- Absolute paths start at `crate::`; relative ones use `self::` and `super::`.
- `use` creates scope-local shortcuts; `as` renames.
- Import modules for functions, items for types and traits.
- `pub use` re-exports to give a library a clean API.
