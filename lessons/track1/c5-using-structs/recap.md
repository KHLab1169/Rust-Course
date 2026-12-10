# Recap: Using structs

## Summary

- Structs group named fields; tuple structs have unnamed fields; unit-like structs have none.
- Field init shorthand and ..other update syntax reduce repetition; update syntax can move fields.
- #[derive(Debug)] enables {:?} and {:#?}; dbg! prints a value with its location and returns it.
- Methods live in impl blocks and take &self, &mut self or self; associated functions have no self.
- Self is an alias for the type inside its impl block, often used in constructors like new.

## Functions

| Call | What it does |
| --- | --- |
| struct Name { field: Type } | Define a struct with named fields. |
| struct Meters(f64); | Define a tuple struct (newtype). |
| Name { ..other } | Fill the remaining fields from another instance. |
| #[derive(Debug)] | Generate Debug formatting. |
| dbg!(expr) | Print an expression and its value to stderr. |
| impl Name { fn m(&self) } | Add methods to a type. |
| Name::new() | Call an associated function. |

## Next

Chapter 6 introduces enums, Rust's way of saying a value is one of several possibilities, and match to handle each one.
