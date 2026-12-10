# RefCell and interior mutability

Borrow rules checked at run time with RefCell, borrow and borrow_mut, the panic when the rules are broken, a mock object for tests, and Rc<RefCell<T>> for shared mutable data.

## Idea

The borrowing rules are normally checked at compile time. **`RefCell<T>`** moves the check to **run time**: it allows **interior mutability**, changing data through a shared reference, while still enforcing "many readers or one writer". `cell.borrow()` returns a `Ref<T>` (a shared borrow) and `cell.borrow_mut()` a `RefMut<T>` (a mutable borrow); RefCell counts the active borrows, and if you break the rules, for example by calling `borrow_mut` while another borrow is alive, the program **panics** instead of refusing to compile.

Why give up compile-time checking? Some correct designs are impossible to express statically. A classic case is a **mock object** in tests: a trait method takes `&self`, but the mock needs to record each call, which means mutating itself. With a `RefCell<Vec<String>>` field, the mock can push messages through `&self`. For simple Copy values, `Cell<T>` offers `get`/`set` with no borrowing at all.

Combining **`Rc<RefCell<T>>`** gives **shared, mutable** data with several owners: each owner can borrow mutably when needed, one at a time. It is powerful but moves errors to run time, so keep borrows short (borrow, use, drop in one expression), and prefer plain ownership when it works. Like Rc, RefCell is single-threaded; the thread-safe counterparts are `Mutex` and `RwLock`.

## How

- `RefCell::new(v)`; `.borrow()` → `Ref<T>`, `.borrow_mut()` → `RefMut<T>`.
- Breaking the rules panics at run time ("already borrowed").
- `try_borrow_mut()` returns a Result instead of panicking.
- `Cell<T>` for Copy values: `get`, `set`, no borrows.
- `Rc<RefCell<T>>` = several owners that can mutate; keep borrows short.

## Common mistakes

**Holding a `borrow()` across code that calls `borrow_mut()`.** Panics at run time. Keep borrows short.

**Reaching for RefCell first.** Restructure ownership if you can; RefCell is for cases the compiler cannot verify.

**Using RefCell across threads.** It is not thread-safe; use Mutex or RwLock.

## Key points

- `RefCell<T>` checks borrowing rules at run time, enabling interior mutability.
- `borrow`/`borrow_mut` panic on conflicts; `try_` versions return Results.
- Mocks that record calls through `&self` are a classic use.
- `Rc<RefCell<T>>` gives shared, mutable, single-threaded data.
