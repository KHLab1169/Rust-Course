# Find the root

Using the Node type from the example, write fn root_value(node: &Rc<Node>) -> i32 that follows parent links up until there is no parent. Build a three-level tree and test it.

## Hints

- Loop while node.parent.borrow().upgrade() returns Some(p), moving to p.
- Keep the current node in a variable of type Rc<Node>.
- Link each child with Rc::downgrade(&parent).

## Explanation

The upgrade result is stored in a variable before the match so the RefCell borrow ends before current is replaced; matching on current.parent.borrow().upgrade() directly would hold the borrow too long.

## Checklist

- Using the Node type from the example, write fn root_value(node: &Rc<Node>) -> i32 that follows parent links up until there is no parent
- Build a three-level tree and test it
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
