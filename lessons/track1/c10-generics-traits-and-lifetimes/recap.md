# Recap: Generics, traits and lifetimes

## Summary

- Generics write code once for many types; trait bounds say what those types must be able to do.
- Generic code is monomorphised, so it is as fast as code written for each type.
- Traits define shared behaviour, can have default methods, and can be used as bounds, with impl Trait or where clauses.
- The orphan rule limits implementations to traits or types from your own crate.
- Lifetime annotations describe how references relate so the compiler can reject dangling ones; elision fills most in.
- 'static references live for the entire program, like string literals.

## Functions

| Call | What it does |
| --- | --- |
| fn f<T: Trait>(x: T) | A generic function with a trait bound. |
| impl<T> Type<T> { } | Methods for every T. |
| trait Name { fn m(&self); } | Define a trait. |
| impl Trait for Type { } | Implement a trait. |
| &impl Trait / -> impl Trait | Accept or return some type implementing a trait. |
| where T: A + B | Multiple bounds, written after the signature. |
| fn f<'a>(x: &'a str) -> &'a str | Annotate how long a returned reference is valid. |

## Next

Chapter 11 shows how to write and organise automated tests, which you have already been using in exercises.
