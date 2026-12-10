# Rc and shared ownership

Share ownership of one value with Rc, clone the pointer instead of the data, and watch the strong count change.

## Idea

Sometimes one value genuinely has **several owners**: a node in a graph pointed to by many edges, or a shared configuration used by many parts of a program, where nobody can say which part will finish last. **`Rc<T>`** (reference counted) enables this for single-threaded code. `Rc::new(value)` puts the value on the heap with a counter; **`Rc::clone(&rc)`** creates another owner by incrementing the counter, without copying the data. When an owner is dropped the count goes down, and when it reaches zero the value itself is dropped.

`Rc::strong_count(&rc)` shows how many owners exist, which is handy for learning and debugging. The convention is to write `Rc::clone(&a)` rather than `a.clone()`, to make it obvious at a glance that this is a cheap pointer copy, not a deep clone.

Rc gives **shared, read-only** access: you cannot get a `&mut T` from an `Rc<T>`, because several owners modifying the same data would break the borrowing rules. Combine it with `RefCell` (next lesson) when shared data must change. Rc is **not thread-safe** (its counter is not atomic), and the compiler stops you from sending it to another thread; the thread-safe equivalent is `Arc` (chapter 16).

## How

- `let a = Rc::new(value);` `let b = Rc::clone(&a);` (cheap: increments a counter).
- `Rc::strong_count(&a)` shows the number of owners.
- The value is dropped when the last Rc is dropped.
- Shared access is read-only; add RefCell for mutation.
- Single-threaded only; use `Arc` across threads.

## Common mistakes

**Using Rc when a single owner would do.** Plain ownership or borrowing is simpler and free.

**`a.clone()` that looks like a deep copy.** Write `Rc::clone(&a)` to signal a cheap pointer copy.

**Sending Rc to threads.** It is not thread-safe; use Arc.

## Key points

- `Rc<T>` allows several owners of one heap value, single-threaded.
- `Rc::clone` increments a counter; the value drops when the count reaches zero.
- Access through Rc is read-only.
- Use Arc for the same idea across threads.
