# Find the root

Using the Node type from the example, write root_value, which follows parent links up until a node has no parent. Build a three-level tree and test it.

Specification:
- struct Node { value, parent: RefCell<Weak<Node>>, children: RefCell<Vec<Rc<Node>>> }, new_node(value) and add_child(parent, child) are written for you.
- fn root_value(node: &Rc<Node>) -> i32 follows parent links up from node until it reaches a node with no parent, and returns that node's value.
- In main, build a three-level tree and print the root's value as seen from the leaf.

Examples:
- With a root of 1, its child 2, and 2's child 3, root_value(&leaf) is 1.

Edge cases: root_value(&root) is the root's own value.

## Hints

- Keep the current node in a variable of type Rc<Node>, starting with Rc::clone(node).
- Loop: let parent = current.parent.borrow().upgrade(); then match parent.
- Some(p) moves current up to p; None means current is the root.

## Explanation

The upgrade result is stored in a variable before the match so the RefCell borrow ends before current is replaced; matching on current.parent.borrow().upgrade() directly would hold the borrow too long.
