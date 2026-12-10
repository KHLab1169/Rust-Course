# Recap: Understanding ownership

## Summary

- Each value has exactly one owner, and the value is dropped when the owner goes out of scope.
- Assigning or passing a heap value such as String moves it; clone makes a deep copy; Copy types are duplicated.
- References borrow without owning; &T is shared and read-only, &mut T is exclusive and can change the value.
- You may have one mutable reference or many shared ones at a time, never both; borrows end at their last use.
- Slices (&str, &[T]) refer to part of existing data; prefer &str and &[T] parameters.

## Functions

| Call | What it does |
| --- | --- |
| String::from("x") | Create an owned, growable string. |
| s.clone() | Deep copy of a value. |
| &s / &mut s | Borrow shared or mutably. |
| *r = value | Write through a mutable reference. |
| &s[a..b] | Slice part of a string or array. |
| s.as_bytes() | View a string as bytes. |

## Next

With ownership in hand, Chapter 5 shows how to group related data into your own types with structs.
