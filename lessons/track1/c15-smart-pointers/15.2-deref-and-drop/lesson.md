# Deref and Drop

Implement Deref so a type behaves like a reference, deref coercion in function calls, implement Drop for cleanup, and drop a value early with std::mem::drop.

## Idea

Two traits make smart pointers feel like the values they hold. **`Deref`** lets a type behave like a reference: implementing `fn deref(&self) -> &Self::Target` makes `*my_box` work, and Rust inserts that call for you. More importantly, it enables **deref coercion**: when a function expects `&str` and you pass `&String` (or `&Box<String>`), Rust applies `deref` as many times as needed to make the types match. That is why `&String` works wherever `&str` is expected, and why you rarely write `&*` by hand. `DerefMut` does the same for mutable references.

**`Drop`** customises what happens when a value goes out of scope: implement `fn drop(&mut self)` and Rust calls it automatically, which is how Box frees its heap memory, files close themselves and locks release. Values are dropped in **reverse order** of declaration, so things created later, which may depend on earlier ones, are cleaned up first.

You cannot call `drop` as a method yourself (that would risk a double free when Rust calls it again at the end of scope). To clean up early, call the function **`std::mem::drop(value)`** (in the prelude as `drop`), which takes ownership and lets the value go out of scope immediately: useful for releasing a lock or closing a file before the end of a function.

## How

- `impl Deref for T { type Target = U; fn deref(&self) -> &U { ... } }`.
- Deref coercion: `&String` → `&str`, `&Box<T>` → `&T`, automatically.
- `impl Drop for T { fn drop(&mut self) { ... } }` for cleanup.
- Drop order: reverse of declaration.
- `drop(value)` releases early; `value.drop()` is not allowed.

## Common mistakes

**Writing `&*value` everywhere.** Deref coercion usually does it for you.

**Implementing Deref to simulate inheritance.** It is meant for smart pointers; it surprises readers elsewhere.

**Calling `.drop()`.** Use `drop(value)` for early cleanup.

## Key points

- `Deref` makes a smart pointer usable like a reference.
- Deref coercion converts `&Box<String>` → `&String` → `&str` automatically.
- `Drop` runs cleanup code at the end of scope, in reverse order.
- `drop(value)` releases a value early.
