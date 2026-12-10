# Examples for 4.1

## Worked example: Moves, clones and copies

The rules: each value has one owner, there is only one owner at a time, and the value is dropped when its owner goes out of scope. Moving instead of copying means two variables can never free the same memory. Simple values that live entirely on the stack, like integers, bool and char, implement Copy and are duplicated instead of moved.

## Example 1: Moves, clones, copies and scopes

After the move, only `s2` owns the text; the clone has its own heap buffer, which is why the pointers differ. Integers are simply copied. `inner` is dropped at the closing brace of its block: Rust frees its heap memory right there, and using `inner` after the block would not compile.

## Example 2: Using a value after it moved

The compiler rejects the use of `greeting` after the move and explains why: `String` does not implement `Copy`, so assignment moved it. It even points at the line where the move happened and suggests `.clone()` if a copy is really needed. This is the compile-time check that makes double frees impossible.
