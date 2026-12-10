# Examples for 20.1

## Worked example: A safe wrapper around unsafe code

Inside unsafe you may dereference raw pointers, call unsafe functions, access mutable statics, implement unsafe traits and access union fields. The borrow checker still runs; unsafe only means you, not the compiler, are guaranteeing these operations are valid. Wrapping them in a safe function with a SAFETY comment keeps the risky part tiny and reviewable.

## Example 1: A safe split_at_mut built on raw pointers

`split_at_mut` has a safe signature: it checks the bounds, then uses raw pointers to create two mutable slices the borrow checker could not prove disjoint. Callers modify both halves with no `unsafe` in sight. Dereferencing a raw pointer and touching a mutable static both required `unsafe`, each with a SAFETY comment stating why it is sound.

## Example 2: The borrow checker can't see that the halves don't overlap

Without unsafe code, the compiler sees two mutable borrows of `values` at the same time and refuses, even though the ranges never overlap. This is exactly the situation unsafe exists for: a correct program the checker cannot prove, wrapped in a small, carefully justified block.
