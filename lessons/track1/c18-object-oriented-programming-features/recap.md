# Recap: Object-oriented programming features

## Summary

- Rust supports encapsulation (private fields) and polymorphism (traits) but not inheritance.
- Default trait methods and composition provide code reuse.
- Box<dyn Trait> stores mixed types; calls go through a vtable (dynamic dispatch).
- Generics are resolved at compile time (static dispatch); pick dyn for mixed collections or plug-ins.
- Only dyn compatible traits (no Self returns, no generic methods) can be trait objects.
- The state pattern can use trait objects (checked at run time) or separate types (checked at compile time).

## Functions

| Call | What it does |
| --- | --- |
| Box<dyn Trait> | An owned trait object. |
| &dyn Trait | A borrowed trait object. |
| Vec<Box<dyn Trait>> | A collection of mixed types. |
| fn m(self: Box<Self>) | A method that consumes a boxed self. |
| option.take() | Move the value out, leaving None. |

## Next

Chapter 19 covers every kind of pattern Rust supports and everywhere you can use them.
