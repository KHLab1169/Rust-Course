# Recap: Advanced features

## Summary

- unsafe unlocks five extra powers but keeps every other check; keep unsafe blocks small, wrapped in safe APIs, with SAFETY comments.
- Associated types, default type parameters, operator traits, supertraits and fully qualified syntax give fine control over traits.
- The newtype pattern adds type safety and gets around the orphan rule at no cost.
- Type aliases shorten long types; ! is the never type; ?Sized allows dynamically sized types.
- fn pointers are plain function addresses; closures can be returned with impl Fn or Box<dyn Fn>.
- macro_rules! macros match code patterns and expand at compile time; procedural macros transform token streams.

## Functions

| Call | What it does |
| --- | --- |
| unsafe { ... } | A block allowed to use unsafe operations. |
| &raw const x / &raw mut x | Create raw pointers. |
| impl Add for T { type Output } | Overload the + operator. |
| Trait::method(&value) | Call a specific trait's method. |
| trait A: B | A supertrait requirement. |
| type Alias = LongType; | A type alias. |
| fn(i32) -> i32 | A function pointer type. |
| macro_rules! name { (pattern) => { expansion } } | A declarative macro. |

## Next

Chapter 21 brings everything together in the book's final project, a multithreaded web server.
