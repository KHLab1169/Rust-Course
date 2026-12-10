# Traits

Define and implement traits, default methods, traits as parameters with impl Trait and bounds, multiple bounds and where clauses, returning impl Trait, and blanket implementations.

## Idea

A **trait** defines behaviour that types can share: a set of method signatures, like an interface. `trait Summary { fn summarize(&self) -> String; }` says "anything that implements Summary can produce a summary". Each type provides its own implementation in an `impl Summary for Article` block. Traits can also provide **default methods** with a body, which implementors get for free and may override; a default method can call other methods of the trait, so implementing one small required method can unlock several.

Traits become powerful as **bounds**. A function parameter `item: &impl Summary` accepts any type that implements the trait; the longer form `fn notify<T: Summary>(item: &T)` means the same and is needed when two parameters must be the same type. Combine traits with `+` (`T: Summary + Display`), and move long bounds into a **`where` clause** for readability. Returning `impl Trait` hides the concrete type behind the trait, which is essential for closures and iterators.

One rule keeps the ecosystem coherent, the **orphan rule**: you can implement a trait for a type only if the trait or the type is defined in your crate. You can implement `Display` for your `Article`, or your `Summary` for `Vec<T>`, but not the standard `Display` for the standard `Vec`. Many useful traits can be **derived** automatically: `#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]`.

## How

- `trait Name { fn required(&self) -> T; fn provided(&self) -> T { ... } }`.
- `impl Name for Type { ... }`; default methods may be overridden.
- Parameters: `&impl Trait` or `<T: Trait>`; combine with `+`; use `where` for long bounds.
- Return `impl Trait` to hide a concrete type.
- Orphan rule: your trait or your type. Derive common traits when possible.

## Common mistakes

**Huge traits.** Small, focused traits are easier to implement and combine.

**`&dyn Trait` everywhere when generics would do.** `impl Trait` is statically dispatched and usually faster (trait objects are chapter 18).

**Fighting the orphan rule.** Wrap the foreign type in a newtype.

## Key points

- Traits define shared behaviour; types implement them.
- Default methods give behaviour for free and can build on required ones.
- Use traits as bounds: `impl Trait`, `<T: Trait>`, `+` and `where`.
- The orphan rule keeps implementations unambiguous.
