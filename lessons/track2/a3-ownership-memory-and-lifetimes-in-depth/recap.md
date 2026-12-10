# Recap: Ownership, memory and lifetimes in depth

## Summary

- Stack values have a size known at compile time; heap data is reached through pointers such as Box, String and Vec.
- Moves copy only the stack part; clones copy the heap data too.
- The niche optimisation makes Option of a non-null pointer free.
- Split borrows, mem::take and mem::replace, append and Cow solve most "cannot borrow" situations without clones.
- Name lifetimes when the output borrows from a struct's data rather than from self; T: 'static means no short-lived references.

## Functions

| Call | What it does |
| --- | --- |
| std::mem::size_of::<T>() | The size of a type in bytes. |
| std::mem::take(&mut x) | Move out, leaving the default value. |
| std::mem::replace(&mut x, new) | Swap in a new value, returning the old. |
| vec.append(&mut other) | Move every element across. |
| Cow::Borrowed / Cow::Owned | Borrow when possible, own when necessary. |
| "T: 'static" | A type with no expiring references. |

## Next

A04 designs proper error types for libraries and applications.
