# Closures

Closure syntax and type inference, capturing by reference, by mutable reference or by move, the FnOnce, FnMut and Fn traits, and passing closures to functions like sort_by_key.

## Idea

A **closure** is an anonymous function you can store in a variable or pass to another function, and unlike a regular `fn`, it can **capture** values from the scope where it is defined: `let limit = 10; let small = |n: i32| n < limit;`. Closures are written with pipes around the parameters, and types are usually **inferred**, though you can annotate them. Once inferred for a closure, the types are fixed: calling it first with an `i32` and then with a `String` is an error.

A closure captures each variable in the least demanding way its body allows: by **shared reference** if it only reads, by **mutable reference** if it changes the variable, and by **value** (moving it in) if it consumes it. The `move` keyword forces capture by value, which is required when the closure must outlive the current scope, such as a closure passed to a new thread.

How a closure captures determines which **`Fn` traits** it implements, and functions that take closures state which they need. **`FnOnce`**: can be called at least once (every closure; one that moves a captured value out can only be called once). **`FnMut`**: can be called repeatedly and may mutate captured state. **`Fn`**: can be called repeatedly without mutating anything. `unwrap_or_else` takes an `FnOnce`, `sort_by_key` an `FnMut`, and a function you call from several threads would need `Fn`.

## How

- `let add = |a: i32, b: i32| a + b;` or with inferred types `|x| x + 1`.
- Captures by reference, mutable reference or value, as the body needs.
- `move |x| ...` forces capture by value (threads, returned closures).
- Accept closures with `impl Fn(T) -> U`, `impl FnMut(...)`, `impl FnOnce(...)`.
- `FnOnce` ⊇ `FnMut` ⊇ `Fn`: ask for the least restrictive trait you can.

## Common mistakes

**Asking for `Fn` when `FnMut` or `FnOnce` would do.** Callers can then pass fewer closures. Ask for the least you need.

**Forgetting `move` for threads or returned closures.** The borrow would outlive the data.

**Expecting a closure's types to stay generic.** After the first call they are fixed.

## Key points

- Closures are anonymous functions that capture their environment.
- They capture by reference, mutable reference or value; `move` forces value.
- `Fn`, `FnMut` and `FnOnce` describe how a closure may be called.
- Functions accept closures with `impl Fn...` bounds.
