# A linked stack

Build the classic singly linked list as a stack. Each node owns the next one through Option<Box<Node<T>>>, which is how Rust expresses 'a pointer that may be null' safely.

Specification:
- Stack::new() is empty; Default does the same.
- push(value) adds to the top; pop() removes and returns the top, or None when empty.
- peek() returns a reference to the top without removing it.
- len() and is_empty() report the size.
- reverse() reverses the stack in place by relinking the nodes (no cloning, so it works for any T).
- to_vec() returns references to the values from top to bottom.

Example: after push(1), push(2), push(3), to_vec() is [&3, &2, &1] and pop() is Some(3).

Hint: Option::take() moves a value out of a field and leaves None behind, which is the key move for linked structures.

## Hints

- push: take the old head out with self.head.take(), make it the new node's next, and store the new node as head.
- pop: self.head.take()? gives the node or returns None; put node.next back as the head and return node.value.
- reverse: move nodes one at a time from the old list to a new one: take current's next, point the node at the reversed list, and make it the new front.

## Explanation

A linked list in Rust is the standard lesson in ownership: every node has exactly one owner, so 'moving a pointer' becomes Option::take, which leaves None behind and hands you the Box. That is why reverse needs no unsafe code and no cloning. In real programs Vec and VecDeque are almost always faster, because their items sit next to each other in memory, and a very long list of boxes needs a hand-written Drop to avoid deep recursion. The pattern still matters: trees, graphs with arenas, and parsers all use Option<Box<T>>.
