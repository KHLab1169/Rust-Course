# Generic stack

Fill in a generic Stack<T> backed by a Vec<T>: push, pop, peek, len and is_empty.

Specification:
- struct Stack<T> { items: Vec<T> } and new are given.
- push adds an item on top; pop removes and returns the top item, or None when empty; peek returns a reference to the top item without removing it.
- len returns how many items there are, and is_empty whether there are none.

Examples:
- After pushing "a" then "b", pop returns Some("b"), then peek returns Some(&"a") and len is 1.

Edge cases: pop and peek on an empty stack return None.

## Hints

- The top of the stack is the end of the Vec: push and pop work there.
- self.items.last() gives an Option<&T> for peek.
- len and is_empty pass the question on to the Vec.

## Explanation

A stack is last in, first out, and the end of a Vec is the cheap place to add and remove. Taking from the front with remove(0) would make it a queue, and moves every other item each time. Because Stack is generic, the same code works for strings, numbers or anything else.
