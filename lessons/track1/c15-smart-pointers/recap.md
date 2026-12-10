# Recap: Smart pointers

## Summary

- Box<T> puts a value on the heap; it enables recursive types and cheap moves of large data.
- Deref lets a type act like a reference, and deref coercion inserts conversions in calls.
- Drop runs cleanup when a value goes out of scope; std::mem::drop ends a value early.
- Rc<T> gives shared ownership on one thread; Rc::clone only bumps a counter.
- RefCell<T> moves borrow checking to run time for interior mutability; Rc<RefCell<T>> shares mutable data.
- Rc cycles leak memory; use Weak<T> for back links and upgrade to use them.

## Functions

| Call | What it does |
| --- | --- |
| Box::new(x) | Allocate x on the heap. |
| impl Deref for T { type Target } | Make a type behave like a reference. |
| impl Drop for T | Run code when a value is dropped. |
| Rc::new / Rc::clone / Rc::strong_count | Shared ownership and its count. |
| RefCell::new / .borrow() / .borrow_mut() | Run-time checked borrows. |
| Rc::downgrade(&rc) / weak.upgrade() | Create and use a Weak reference. |

## Next

Chapter 16 takes these ideas to multiple threads with Arc, Mutex and channels.
