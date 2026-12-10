# Generic stack

Implement struct Stack<T> backed by a Vec<T> with push, pop -> Option<T>, peek -> Option<&T>, len and is_empty.

## Hints

- struct Stack<T> { items: Vec<T> }
- pop and peek can delegate to Vec::pop and Vec::last.
- Add impl<T> Default for Stack<T> or a new() that returns Stack { items: Vec::new() }.

## Explanation

Wrapping a Vec in your own type lets you expose only the operations that make sense, here last-in, first-out. Clippy will suggest a Default impl when you write new() with no arguments; it is worth adding.

## Checklist

- Implement struct Stack<T> backed by a Vec<T> with push, pop -> Option<T>, peek -> Option<&T>, len and is_empty
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
