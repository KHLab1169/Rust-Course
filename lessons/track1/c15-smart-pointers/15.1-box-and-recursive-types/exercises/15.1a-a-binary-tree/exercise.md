# A binary tree

Define enum Tree { Leaf, Node(Box<Tree>, i32, Box<Tree>) } with insert(self, v: i32) -> Tree for a binary search tree, plus contains and an in-order to_vec.

## Hints

- insert matches self; inserting into a Leaf makes a Node with two Leaf children.
- Smaller values go left, larger or equal go right.
- to_vec visits left, then the value, then right.

## Explanation

l.insert(v) works on a Box<Tree> because of Deref, covered next; it calls Tree::insert on the boxed value. Taking self by value avoids any need for mutable references inside the tree.

## Checklist

- Define enum Tree { Leaf, Node(Box<Tree>, i32, Box<Tree>) } with insert(self, v: i32) -> Tree for a binary search tree, plus contains and an in-order to_vec
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
