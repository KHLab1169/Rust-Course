# A binary tree

Write insert, contains and an in-order to_vec for a binary search tree built from enum Tree { Leaf, Node(Box<Tree>, i32, Box<Tree>) }.

Specification:
- enum Tree { Leaf, Node(Box<Tree>, i32, Box<Tree>) } is written for you: Node holds the left subtree, a value and the right subtree.
- fn insert(self, v: i32) -> Tree returns the tree with v added: smaller values go left, equal or larger values go right.
- fn contains(&self, v: i32) -> bool says whether v is anywhere in the tree.
- fn to_vec(&self) -> Vec<i32> returns the values in order: the left subtree's, then the node's value, then the right subtree's.

Examples:
- Inserting 5, 2, 8, 1 and 9 into Tree::Leaf gives a tree whose to_vec() is vec![1, 2, 5, 8, 9] and whose contains(8) is true.

Edge cases: Tree::Leaf.to_vec() is empty and contains nothing. Inserting a value twice keeps both copies.

## Hints

- insert matches self; inserting into a Leaf makes a Node with two Leaf children.
- contains only needs to look down one side: the left one if v is smaller than the node's value.
- to_vec visits left, then the value, then right: extend a Vec with each part.

## Explanation

l.insert(v) works on a Box<Tree> because of Deref, covered next; it calls Tree::insert on the boxed value. Taking self by value avoids any need for mutable references inside the tree.
