# Practice: Parents with Weak

Write a tree where children know their parent through a Weak reference, so there is no reference cycle.

Specification:
- Node { value: i32, parent: RefCell<Weak<Node>>, children: RefCell<Vec<Rc<Node>>> } is given, with Node::new(value).
- add_child(parent: &Rc<Node>, value: i32) -> Rc<Node> creates the child, sets its parent and adds it to the parent's children.
- path_to_root(node: &Rc<Node>) -> Vec<i32> returns the values from node up to the root.

Examples:
- root 1 with child 2 with child 3: path_to_root(&three) is [3, 2, 1]

Edge cases: once the root is dropped, a child's parent upgrade gives None; the root's strong count is 1 (children hold only weak references).

## Hints

- Rc::downgrade(parent) makes a Weak pointer that doesn't keep the parent alive.
- Set it with *child.parent.borrow_mut() = ...
- upgrade() turns a Weak into Option<Rc>: None once the parent is gone.

## Explanation

Strong references point down the tree and weak ones point up, so dropping the root frees everything. If children held an Rc to their parent, parent and child would keep each other alive forever: a memory leak that Rust's safety rules don't prevent.
