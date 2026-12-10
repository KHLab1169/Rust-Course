# Code organisation and visibility

Visibility levels pub, pub(crate) and pub(super), a prelude module, organising a crate by feature rather than by type, and keeping the public API small.

## Idea

Visibility in Rust is more fine-grained than public versus private. **`pub`** exposes an item to everyone who can reach its module. **`pub(crate)`** exposes it anywhere in the current crate but not to users of the library, perfect for helpers shared between modules. **`pub(super)`** exposes it to the parent module only, and `pub(in path)` to a chosen ancestor. Private (the default) means the current module and its descendants.

Getting visibility right keeps a library's **public API** small and stable: everything `pub` (and reachable) is a promise you can't change without a major version bump, while `pub(crate)` items can be refactored freely. Many crates add a **prelude** module that re-exports the most common items (`pub use crate::{Client, Config, Error};`), so users write `use mylib::prelude::*;`.

**Organise by feature**, not by kind. A `orders/` module containing the order types, validation, storage and tests for orders beats separate `models/`, `services/` and `utils/` folders, because most changes touch one feature and the module boundary becomes a natural encapsulation boundary. Tools: `cargo doc` shows exactly what is public; the compiler's `unreachable_pub` lint (off by default; turn it on with `#![warn(unreachable_pub)]`) flags `pub` items that aren't actually exported.

## How

- `pub` (everyone), `pub(crate)` (this crate), `pub(super)` (parent), private (this module).
- Keep the public API minimal; use `pub(crate)` for internal sharing.
- A `prelude` module re-exports common items.
- Organise modules by feature; each feature module hides its internals.
- Check the public surface with `cargo doc`.

## Common mistakes

**`pub` on everything.** Each public item is an API promise. Default to private, then `pub(crate)`.

**Modules organised by layer** (`models`, `utils`). Organise by feature so changes stay local.

**Users needing ten imports.** Offer a prelude or re-export key types at the root.

## Key points

- `pub`, `pub(crate)`, `pub(super)` and private control exactly who sees what.
- Keep the public API minimal and stable.
- Preludes and re-exports make the API convenient.
- Organise by feature; module boundaries encapsulate.
