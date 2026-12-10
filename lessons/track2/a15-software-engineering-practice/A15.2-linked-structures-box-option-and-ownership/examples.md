# Examples for A15.2

## Worked example: A binary search tree with Option<Box<Node>>

Option<Box<Node>> is Rust's safe 'pointer that may be null': None is the empty slot, and the Box gives the node a fixed size and a single owner. Passing &mut Option<Box<Node>> lets insert fill the slot it reaches. Walking left, node, right gives sorted output; inserting sorted data gives a chain, which is why the standard library's BTreeMap is a balanced B-tree instead.

## Example 1: A queue made of two stacks, and why take() matters

Without `take()`, `let next = *head;` would try to move out of a borrowed place and fail to compile: Rust will not leave the field empty behind your back. Two stacks make a queue with O(1) amortised cost because each item is moved between them at most once, a classic interview exercise that falls out naturally here.

## Example 2: An arena graph: nodes in a Vec, links as indices

The cycle from mail back to api would be impossible with Box (two owners) and awkward with Rc (it leaks unless one side is Weak). Storing nodes in a Vec and links as indices sidesteps ownership entirely, keeps the nodes next to each other in memory, and makes the depth-first search a few lines.
