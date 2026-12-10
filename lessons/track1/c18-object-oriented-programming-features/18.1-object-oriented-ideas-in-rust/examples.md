# Examples for 18.1

## Worked example: Encapsulation with a private field

Because the fields are private, the cached average can never disagree with the list. Rust gives you encapsulation and polymorphism, and shares code through default trait methods and composition rather than inheritance.

## Example 1: Encapsulation that protects an invariant

Because `list` and `average` are private, the only ways to change the collection are `add` and `remove`, and both keep the cached average correct. Outside code cannot push to the list directly and forget to update the average; the invariant is guaranteed by the type itself.

## Example 2: Code reuse without inheritance

The default `describe` method is written once and reused by every implementor, which is the code-reuse half of inheritance; Bird replaces it with its own version. `Pet` contains an animal rather than inheriting from it: composition, the usual Rust way to build bigger types from smaller ones.
