# Reference cycles and Weak

How two Rc values pointing at each other leak memory, and how Weak references for parent links break the cycle, with upgrade, strong_count and weak_count.

## Idea

Rust's guarantees prevent memory errors, but not **memory leaks**. With `Rc` and `RefCell`, two values can point at each other: A holds an Rc to B and B holds an Rc to A. Each keeps the other's strong count above zero, so when the program drops its own references, neither count reaches zero and neither value is ever freed: a **reference cycle**.

The fix is **`Weak<T>`**, a non-owning reference. `Rc::downgrade(&rc)` creates a Weak pointer, which increments a separate `weak_count` but not the strong count, so it does not keep the value alive. To use it, call **`upgrade()`**, which returns `Option<Rc<T>>`: `Some` if the value still exists, `None` if it has been dropped. Code must handle that possibility, which is exactly right for a reference that does not own its target.

The rule of thumb for trees and graphs: **owning** relationships use `Rc` (a parent owns its children), and **back-references** use `Weak` (a child refers to its parent without owning it). Dropping the parent then frees it, and its children's `Weak` parent links simply return `None` from `upgrade`.

## How

- Cycles of `Rc` leak: counts never reach zero.
- `Rc::downgrade(&rc)` → `Weak<T>`; doesn't affect the strong count.
- `weak.upgrade()` → `Option<Rc<T>>`; `None` once the value is gone.
- Parents own children with `Rc`; children point to parents with `Weak`.
- `Rc::strong_count` and `Rc::weak_count` help check ownership.

## Common mistakes

**Rc in both directions of a relationship.** Cycles leak. Use Weak for back-references.

**Unwrapping `upgrade()` without thought.** The target may be gone; handle `None`.

**Assuming Rust prevents all leaks.** It prevents memory unsafety, not cycles.

## Key points

- Rc cycles keep counts above zero: a memory leak.
- `Weak<T>` refers without owning; `upgrade()` returns an Option.
- Owners use Rc; back-references use Weak.
- Check ownership with `strong_count` and `weak_count`.
