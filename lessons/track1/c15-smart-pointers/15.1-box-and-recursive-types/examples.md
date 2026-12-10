# Examples for 15.1

## Worked example: A cons list with Box

Without Box, List would contain a List directly, so its size would be infinite and the compiler would refuse it. A Box is a pointer of known size, so the enum's size becomes fixed. Box is also how you move a large value cheaply or store a trait object.

## Example 1: A cons list and a binary search tree with Box

Each `Cons` holds its value and a Box pointing to the rest, so the type has a fixed size. The tree's children are `Option<Box<Node>>`: no child is `None`, and inserting walks down until it finds an empty spot. A Box is a single 8-byte pointer, and thanks to an optimisation `Option<Box<T>>` is the same size, using the null pointer for `None`.

## Example 2: A type that contains itself directly

Without a Box, a `List` would contain a `List`, which contains a `List`, without end, so its size would be infinite. The compiler names the problem ("recursive type has infinite size") and suggests the fix: insert some indirection such as `Box`.
