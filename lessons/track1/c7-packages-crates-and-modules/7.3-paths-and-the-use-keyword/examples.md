# Examples for 7.3

## Worked example: use, as, super and pub use

The convention is to import the parent module for functions (so calls read hosting::add_to_waitlist()) and the full path for structs and enums (HashMap). pub use lets you present a simpler public structure than your internal one.

## Example 1: use, as, super and pub use

`super::tax::amount` reached a private sibling module from inside `pricing`. `pub use self::model::Item` re-exported the struct so users write `shop::Item` instead of `shop::model::Item`. `as` gave `HashMap` the local name `Stock`, which is how you avoid a clash when two imports share a name, and `pricing::with_tax` shows where the function lives at the call site.

## Example 2: use only applies to its own scope

The `use` at the crate root created a shortcut only for that scope, not for the child module `printing`, so the compiler cannot find `total` there and suggests importing it. Each module needs its own `use` lines, or a path like `super::total()` or `crate::reports::total()`.
