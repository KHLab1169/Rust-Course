# Vectors

Create vectors with Vec::new and vec!, push and pop, read with indexing or get, iterate immutably and mutably, and store different kinds of values with an enum.

## Idea

**`Vec<T>`** is a growable list of values of one type, stored next to each other on the heap. Create one with `Vec::new()` (an annotation like `Vec<i32>` is needed if nothing is pushed yet) or with the `vec![1, 2, 3]` macro. `push` adds to the end and `pop` removes from the end, returning an `Option` (`None` when empty). The vector must be `mut` to change.

Two ways to read an element: indexing `v[2]` returns the value and **panics** if the index is out of range, while `v.get(2)` returns `Option<&T>`, `None` when out of range. Use indexing when an out-of-range index is a bug, `get` when it can legitimately happen (user input).

Iterate with `for x in &v` (shared references), `for x in &mut v` (mutable references, change each element with `*x += 1`) or `for x in v` (takes ownership, consuming the vector). The borrowing rules apply to vectors as a whole: holding a reference to an element while pushing is refused, because `push` may move the whole buffer to a bigger allocation. To store different types in one vector, wrap them in an **enum** (or use trait objects, chapter 18). When a vector is dropped, all its elements are dropped too.

## How

- `Vec::new()`, `vec![...]`, `Vec::with_capacity(n)` if you know the size.
- `push`, `pop` (returns Option), `insert`, `remove`, `len`, `is_empty`, `contains`, `sort`.
- `v[i]` panics if out of range; `v.get(i)` returns Option.
- Iterate: `&v` read, `&mut v` modify (`*x`), `v` consume.
- An enum lets one Vec hold several kinds of value.
- `.collect()` gathers the items an iterator hands out into a collection: `let letters: Vec<char> = "abc".chars().collect();` makes a Vec, and collecting chars into a `String` builds text. The type you ask for decides what gets built. `v.sort()` puts a vector in ascending order and `v.reverse()` flips it.

## Common mistakes

**Holding `&v[0]` while pushing.** The compiler refuses; take what you need first, or copy the value.

**Indexing with untrusted numbers.** Use `get` and handle `None`.

**`for x in v` when you still need `v`.** That consumes it; iterate over `&v`.

## Key points

- `Vec<T>` is a growable, heap-allocated list of one type.
- `push`/`pop`, indexing (panics) versus `get` (Option).
- Iterate with `&v`, `&mut v` or `v` depending on what you need.
- Use an enum to store different kinds of value in one vector.
