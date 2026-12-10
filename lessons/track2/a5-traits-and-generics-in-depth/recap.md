# Recap: Traits and generics in depth

## Summary

- Use IntoIterator and associated types to write APIs that accept many kinds of input.
- Associated types give each implementation exactly one related type, keeping signatures short.
- From, TryFrom, FromStr, AsRef and Default integrate your types with the standard library.
- Ord, PartialOrd, Eq and Hash must agree; tuple comparisons give correct field-by-field ordering.
- PhantomData typestate and const generics move rule checks to compile time at no run-time cost.

## Functions

| Call | What it does |
| --- | --- |
| I: IntoIterator, I::Item: Bound | Generic over anything iterable. |
| trait T { type Item; } | An associated type. |
| impl FromStr for T | Enable .parse(). |
| impl TryFrom<X> for T | A fallible conversion. |
| P: AsRef<Path> | Accept many path-like types. |
| PhantomData<S> | A zero-sized marker for typestate. |
| struct M<const N: usize> | A const generic parameter. |

## Next

A06 covers modules, dependencies, features and documentation the way professional crates do it.
