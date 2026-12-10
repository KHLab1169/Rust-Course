# Generic data types

Generic functions, structs, enums and methods, methods for one concrete type only, and why generics cost nothing at run time (monomorphisation).

## Idea

**Generics** let one piece of code work with many types. Instead of writing `largest_i32`, `largest_f64` and `largest_char`, write `fn largest<T: PartialOrd>(list: &[T]) -> &T` once. `<T>` declares a **type parameter**, and the **bound** `T: PartialOrd` says what the code needs from it: here, the ability to compare with `>`. Without the bound, the compiler refuses, because it cannot assume an arbitrary `T` supports comparison.

Structs, enums and methods can be generic too: `struct Point<T> { x: T, y: T }` holds two values of the same type, and `Point<T, U>` allows different ones. `Option<T>` and `Result<T, E>` are generic enums you already use. In an `impl<T> Point<T>` block, methods work for every `T`; an `impl Point<f64>` block adds methods only for one concrete type (`distance_from_origin` makes sense for floats, not for strings).

Generics cost **nothing at run time**. The compiler performs **monomorphisation**: for each concrete type you actually use, it generates a specialised copy of the code, as if you had written `largest_i32` and `largest_char` by hand. You get the convenience of writing code once with the speed of hand-written specialised code; the price is slightly longer compile times and larger binaries.

## How

- `fn name<T: Bound>(x: T) -> T`; several parameters: `<T, U>`.
- `struct S<T> { field: T }`, `enum E<T> { A(T), B }`.
- `impl<T> S<T> { ... }` for all T; `impl S<f64> { ... }` for one type.
- Add bounds for every capability you use: `PartialOrd`, `Clone`, `Display`, `Copy`.
- Monomorphisation: zero run-time cost, specialised code per type.

## Common mistakes

**Forgetting bounds.** Every operation on `T` needs a trait that provides it.

**Over-generic code.** If a function is only ever used with `String`, take `&str`; generics are for real reuse.

**Thinking generics are slow.** Monomorphisation makes them as fast as specialised code.

## Key points

- Type parameters `<T>` with bounds let code work for many types.
- Structs, enums and methods can be generic; `impl Point<f64>` specialises.
- Bounds state exactly what the code needs from `T`.
- Monomorphisation gives zero-cost generics.
