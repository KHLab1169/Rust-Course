# Bounds, associated types and impl blocks

Accept anything iterable with IntoIterator, associated types such as Iterator::Item in bounds, where clauses with associated type constraints, and inherent versus trait impl blocks.

## Idea

Flexible generic APIs come from choosing the right bounds. To accept "anything I can iterate over", bound on **`IntoIterator`** rather than `Iterator` or a concrete collection: `fn total<I: IntoIterator<Item = u32>>(items: I)` accepts a `Vec`, an array, a range, a `HashSet` or an iterator chain. Bounds can constrain **associated types**: `I: IntoIterator, I::Item: Display` says "the items must be displayable", and `Item = &'a str` pins them exactly.

**`where` clauses** keep complex bounds readable and can express things inline bounds can't, such as bounds on associated types or on types that aren't parameters (`where Vec<T>: Debug`). `impl Trait` in argument position is shorthand for an anonymous type parameter; in return position it hides a concrete type (essential for returning iterator chains and closures).

**Conditional `impl` blocks** add methods only when type parameters meet extra bounds: `impl<T: Display + PartialOrd> Pair<T> { fn largest(&self) ... }`. **Blanket implementations** implement a trait for every type that satisfies a bound (`impl<T: Display> ToString for T` is how every displayable type gets `to_string()`). Together these let a small amount of generic code serve many types precisely.

## How

- Accept iterables with `I: IntoIterator<Item = T>`; constrain `I::Item` in `where`.
- Return iterator chains with `impl Iterator<Item = T> + '_` when borrowing.
- `where` for long or associated-type bounds.
- Conditional impls: `impl<T: Bound> Type<T> { ... }`.
- Blanket impls: `impl<T: Bound> MyTrait for T { ... }`.

## Common mistakes

**Concrete collection parameters** (`&Vec<T>`, `HashSet<T>`). Accept `IntoIterator` or slices.

**Forgetting `+ 'a` on returned iterators that borrow.** The compiler asks for the lifetime.

**Bounds that are stricter than needed.** Every extra bound excludes callers.

## Key points

- `IntoIterator<Item = T>` accepts any iterable.
- Constrain associated types in `where` clauses.
- Conditional impls add methods only when bounds hold.
- Blanket impls give a trait to every type meeting a bound.
