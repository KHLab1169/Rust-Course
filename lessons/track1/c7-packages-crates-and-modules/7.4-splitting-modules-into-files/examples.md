# Examples for 7.4

## Worked example: From one file to several

mod declarations build the module tree; files do not create modules on their own. You only write mod garden; once, in the parent. Everywhere else you refer to it with a path or a use statement.

## Example 1: From one file to several, same paths

Each `mod name;` line points the compiler at a file: `front_of_house.rs` next to `lib.rs`, and `hosting.rs` inside a folder named after its parent. The path `crate::front_of_house::hosting::add_to_waitlist` is identical to the version with everything in one file, so no calling code changed.

## Example 2: The same tree, inline, as the compiler sees it

This is the exact module tree the multi-file layout produces: replacing each inline `mod name { ... }` with `mod name;` and moving its body to the matching file changes nothing for the compiler or for callers. Splitting files is purely an organisational step.
