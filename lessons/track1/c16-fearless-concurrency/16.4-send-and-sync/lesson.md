# Send and Sync

What the Send and Sync marker traits mean, why Rc and RefCell are neither, how the compiler uses them to reject unsafe sharing, and why you rarely implement them yourself.

## Idea

How does the compiler know that `Arc` is safe to share between threads but `Rc` is not? Two **marker traits** with no methods carry that information. A type is **`Send`** if ownership of a value can be **transferred** to another thread. A type is **`Sync`** if it can be **referenced** from several threads at once; precisely, `T` is Sync when `&T` is Send.

Almost every type is both, and the compiler implements them **automatically**: a struct made only of Send fields is Send, and likewise for Sync. The exceptions are deliberate. **`Rc<T>`** is neither, because two threads cloning it at the same moment could corrupt its non-atomic counter. **`RefCell<T>`** is Send but not Sync, because its borrow tracking is not thread-safe. Raw pointers are neither. Their thread-safe counterparts, `Arc`, `Mutex`, `RwLock` and the atomics, are Send and Sync.

`thread::spawn` requires its closure, and everything the closure captures, to be **Send**. So trying to move an Rc into a thread is not a run-time bug waiting to happen; it is a compile error that names the problem. You rarely implement these traits yourself: doing so requires `unsafe`, and it is only needed when building new concurrency primitives.

## How

- `Send`: safe to move to another thread. `Sync`: safe to share `&T` between threads.
- Auto-implemented for types made of Send/Sync parts.
- Not Send/Sync: `Rc`, raw pointers; `RefCell`/`Cell` are not Sync.
- Thread-safe alternatives: `Arc`, `Mutex`, `RwLock`, atomics.
- `thread::spawn` requires `F: Send + 'static`; errors name the non-Send type.

## Common mistakes

**Trying to `impl Send` to silence an error.** It requires unsafe and is almost always wrong. Change the type (Rc → Arc, RefCell → Mutex).

**Thinking Send/Sync are checked at run time.** They are purely compile-time.

**Forgetting that captured values must be Send.** The closure is only as Send as what it captures.

## Key points

- `Send`: transferable to another thread; `Sync`: shareable by reference.
- Implemented automatically from a type's fields.
- Rc and RefCell are not thread-safe; Arc and Mutex are.
- `thread::spawn` requires Send, turning data races into compile errors.
