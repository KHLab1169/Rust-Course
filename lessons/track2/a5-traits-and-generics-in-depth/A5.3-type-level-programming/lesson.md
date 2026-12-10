# Type-level programming

Zero-sized marker types with PhantomData, the typestate pattern for compile-time state checks, const generics for sizes in types, and sealed traits.

## Idea

Rust's type system can carry information that never exists at run time. A **zero-sized type** (ZST), such as a unit struct `struct Meters;`, takes no memory, and **`PhantomData<T>`** lets a struct mention a type parameter it doesn't store, purely to make the compiler track it. Together they encode **units** (`Length<Meters>` vs `Length<Feet>` cannot be added by mistake), **ownership markers** and **states**, all at zero run-time cost.

The **typestate pattern** encodes an object's state in its type: `Connection<Disconnected>`, `Connection<Connected>`, `Connection<Authenticated>`. Each state has only the methods valid in it, and transitions consume `self` and return the next state's type. Calling `send` before `login` is then a compile error, not a run-time check, and the states vanish from the compiled code.

**Const generics** parameterise types by **values**: `struct Matrix<const R: usize, const C: usize>` makes dimensions part of the type, so multiplying a 2×3 by a 2×3 matrix is a compile error while 2×3 by 3×2 type-checks and yields a 2×2. Arrays use this (`[T; N]`), and `fn sum<const N: usize>(a: [i32; N])` works for every array length.

## How

- `PhantomData<T>` to tag a struct with a type it doesn't store.
- Unit structs as markers: `struct Meters; struct Feet;`.
- Typestate: `struct Conn<S> { ..., _state: PhantomData<S> }`; methods in `impl Conn<StateA>`.
- Transitions take `self` and return `Conn<NextState>`.
- Const generics: `struct M<const N: usize>`, `fn f<const N: usize>(a: [T; N])`.

## Common mistakes

**Run-time state flags where order is fixed.** Typestates make misuse a compile error.

**Over-engineering with type-level tricks.** Use them where mistakes are costly; plain enums are often enough.

**Forgetting PhantomData.** An unused type parameter is a compile error without it.

## Key points

- Zero-sized types and PhantomData carry type information for free.
- Unit markers prevent mixing incompatible values.
- Typestate encodes states as types; invalid calls don't compile.
- Const generics put values like dimensions into types.
