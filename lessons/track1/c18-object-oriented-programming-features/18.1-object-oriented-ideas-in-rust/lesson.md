# Object-oriented ideas in Rust

Objects as data plus behaviour, encapsulation with pub and private fields, why Rust has no inheritance, and getting code reuse and polymorphism from traits instead.

## Idea

Is Rust object-oriented? It depends on the definition. **Objects** that bundle data with behaviour: yes, structs and enums with `impl` blocks. **Encapsulation**, hiding implementation details behind a public interface: yes, with `pub` and private fields. **Inheritance**, a type reusing another type's implementation and being usable wherever its parent is: no, Rust has none.

Encapsulation is the important part, and Rust supports it fully. A struct with private fields and public methods can maintain **invariants**: an `AveragedCollection` that keeps a list and its cached average must update the average whenever the list changes, so the list is private and only `add` and `remove` methods change it. Users cannot put the struct into an inconsistent state, and the implementation can change (say, from a `Vec` to a running sum) without breaking them.

Inheritance is usually wanted for two reasons, and Rust covers both differently. **Code reuse**: trait default methods share implementations across types. **Polymorphism**, treating different types through one interface: generics with trait bounds (resolved at compile time) and **trait objects** (resolved at run time, next lesson). Many modern designs prefer composition and traits over inheritance anyway, because inheritance tends to share more code than intended.

## How

- Objects: structs/enums with methods in `impl` blocks.
- Encapsulation: private fields, public methods that preserve invariants.
- No inheritance; reuse code with trait default methods.
- Polymorphism with generics (`impl Trait`) or trait objects (`dyn Trait`).
- Prefer composition: structs containing other structs.

## Common mistakes

**Public fields on types with invariants.** Anyone can break them. Keep fields private.

**Trying to emulate inheritance with Deref.** It confuses readers. Use traits and composition.

**Deep "class hierarchies" ported from other languages.** Small traits and composed structs fit Rust better.

## Key points

- Rust has objects and encapsulation, but no inheritance.
- Private fields plus methods protect invariants.
- Trait default methods provide code reuse.
- Polymorphism comes from generics and trait objects; compose types.
