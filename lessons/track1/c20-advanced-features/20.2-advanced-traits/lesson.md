# Advanced traits

Associated types versus generic parameters, default type parameters and operator overloading with Add, fully qualified syntax for methods with the same name, supertraits, and the newtype pattern for implementing outside traits on outside types.

## Idea

Traits have a few advanced features worth knowing. **Associated types** (`type Item;` inside a trait) name a type the implementor chooses once: `Iterator` has one `Item` per iterator. A **generic parameter** (`trait From<T>`) instead allows many implementations for one type (`From<u8>`, `From<u16>`...). Use an associated type when there is exactly one sensible choice per implementor.

**Default type parameters** set a type parameter's default: `trait Add<Rhs = Self>`, which is why `impl Add for Point` means adding two Points. Implementing `std::ops` traits is **operator overloading**: `Add` for `+`, `Mul` for `*`, `Neg` for unary `-`, `Index` for `[]`, and so on. Override the default when the right-hand side differs: `impl Add<Meters> for Millimeters`.

When two traits give a type methods with the same name, use **fully qualified syntax** to choose: `<Dog as Animal>::name()`. A **supertrait** requires another trait: `trait OutlinePrint: Display` lets the trait's methods use `to_string()`. And the **newtype pattern**, a tuple struct wrapping one value (`struct Wrapper(Vec<String>)`), lets you implement foreign traits on foreign types (sidestepping the orphan rule), add type safety (`Meters` vs `Feet`), or hide an inner type's API, at zero run-time cost.

## How

- Associated type: one choice per implementor (`type Item`); generic param: many impls.
- `impl Add for T` (default `Rhs = Self`); `impl Add<Other> for T` otherwise.
- Operator traits in `std::ops`: Add, Sub, Mul, Neg, Index, AddAssign...
- Disambiguate with `<Type as Trait>::method(...)`.
- Supertraits: `trait A: B`; newtypes: `struct Wrapper(Inner);`.

## Common mistakes

**Generic parameters where an associated type fits.** Callers then must annotate types everywhere.

**Operator overloads with surprising meanings.** `+` should mean something like addition.

**Fighting the orphan rule.** A newtype is the standard, zero-cost answer.

## Key points

- Associated types: one per implementor; generic parameters: many implementations.
- `std::ops` traits overload operators; default type parameters keep the common case short.
- Fully qualified syntax picks between same-named methods.
- Supertraits require other traits; newtypes add safety and bypass the orphan rule.
