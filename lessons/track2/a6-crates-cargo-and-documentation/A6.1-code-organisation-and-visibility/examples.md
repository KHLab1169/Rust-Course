# Examples for A6.1

## Worked example: Visibility levels in one crate

pub(crate) shares an item inside your crate without making it part of the public API, which keeps you free to change it later. A prelude module re-exports the handful of items most users need. Every pub item is a promise you must keep across versions.

## Example 1: Visibility levels in one crate

`id` is public, `total_cents` is `pub(crate)` (readable here in the same crate, hidden from library users), and `notes` is private to `orders`, so outside code reads it only through `history()`. `reset_counters` is `pub(super)`, callable from `shop` but not from `main`, and the prelude re-exports `Order` for a one-line import.

## Example 2: pub(super) stops at the parent

`wipe` is visible to `app` (the parent of `db`) but not to the crate root, so `main` cannot call it and the compiler says the function is private. Restricted visibility lets dangerous helpers be shared exactly as widely as needed and no further.
