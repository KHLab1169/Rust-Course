# Generics, bounds and lifetimes together

Read and write signatures that combine generic type parameters, trait bounds and lifetimes, and use them to build small reusable helpers.

## Idea

Real signatures often combine all three tools: type parameters, trait bounds and lifetimes. Reading them is a skill: take each part in turn. In `fn longest_with_note<'a, T>(x: &'a str, y: &'a str, note: T) -> &'a str where T: Display`, the angle brackets declare a lifetime `'a` and a type `T`; the parameters say `x` and `y` are borrowed for `'a` and `note` is any displayable value; the return borrows for `'a`; the `where` clause states the bound. Lifetimes come first in the list, by convention.

The combination shines in data structures that **borrow** and work with **any type**. A `struct Labelled<'a, T> { label: &'a str, value: T }` can wrap anything while borrowing its label; an `impl<'a, T: Display> Labelled<'a, T>` gives it methods for displayable values. Generic functions over slices of references, such as "find the longest item that matches a predicate", naturally carry all three.

The compiler checks each part independently: bounds say what operations `T` supports, lifetimes say how long references remain valid, and the types make sure everything fits. When a signature gets hard to read, a `where` clause, descriptive type parameter names (`Item` instead of `T`) and a short doc comment help more than clever tricks.

## How

- Order: lifetimes, then types: `<'a, 'b, T, U>`.
- Put long bounds in `where`; name parameters meaningfully when it helps.
- Structs can be generic and borrow: `struct S<'a, T> { r: &'a str, v: T }`.
- `impl<'a, T: Bound> S<'a, T>` adds methods under conditions.
- Read signatures part by part: generics, parameters, return, bounds.

## Common mistakes

**Cramming bounds into the angle brackets.** Use `where` for readability.

**One lifetime for everything when inputs are independent.** Extra lifetimes (`'a`, `'b`) can make a function more flexible for callers.

**Generic parameters that are never needed.** Every parameter should earn its place.

## Key points

- Lifetimes come first, then types, then bounds (often in `where`).
- Generic structs can also borrow, with methods under conditions.
- The compiler checks bounds, lifetimes and types independently.
- Readable names and `where` clauses keep complex signatures understandable.
