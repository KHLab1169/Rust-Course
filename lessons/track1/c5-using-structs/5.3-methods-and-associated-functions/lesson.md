# Methods and associated functions

Methods in impl blocks with &self, &mut self and self, methods with extra parameters, associated functions such as constructors with Self, and multiple impl blocks.

## Idea

**Methods** are functions defined inside an `impl` block for a type, whose first parameter is `self`. They are called with dot syntax (`rect.area()`), and the type of `self` says what the method does with the instance: `&self` borrows it to read (most common), `&mut self` borrows it to modify, and plain `self` takes ownership, consuming the instance (useful when transforming it into something else). Rust automatically adds `&`, `&mut` or `*` at the call site to match, so you always write `rect.area()`.

Methods can take extra parameters after `self`: `rect.can_hold(&other)`. Grouping behaviour with the data in `impl` blocks also organises code: everything you can do with a `Rectangle` is in one place, and other code finds it by typing `rect.` in an editor.

Functions in an `impl` block that do **not** take `self` are **associated functions**, called with `::` on the type: `Rectangle::square(10)`. They are most often **constructors**; by convention `new` is the standard constructor, but descriptive names (`square`, `from_config`, `with_capacity`) are common and clearer. Inside an `impl`, `Self` is an alias for the type. A type can have several `impl` blocks.

## How

- `impl Type { fn method(&self) ... }`; call `value.method()`.
- `&self` to read, `&mut self` to modify, `self` to consume.
- Extra parameters follow `self`: `fn can_hold(&self, other: &Rectangle) -> bool`.
- Associated functions (no `self`): `fn new(...) -> Self`, called `Type::new(...)`.
- `Self` refers to the type inside its `impl`.

## Common mistakes

**Taking `self` by value when `&self` would do.** Callers lose the instance after one call.

**Using `&mut self` for read-only methods.** It needlessly blocks other borrows.

**Constructors that leave fields invalid.** Validate in `new` (or return a `Result`) so instances are always usable.

## Key points

- Methods live in `impl` blocks and take `self`, `&self` or `&mut self`.
- Choose `&self` to read, `&mut self` to modify, `self` to consume.
- Associated functions (no `self`) such as `new` are called with `Type::`.
- `Self` names the type inside its `impl`.
