# Defining and instantiating structs

Named-field structs, field init shorthand, struct update syntax, tuple structs, unit-like structs, and owning data in fields.

## Idea

A **struct** groups related values under one name, with a **named field** for each: `struct User { name: String, email: String, active: bool, logins: u64 }`. Create an instance by giving every field a value, in any order, and read or (if the binding is `mut`) change fields with dot notation. Mutability applies to the whole instance; Rust has no per-field `mut`.

Two shortcuts reduce repetition. **Field init shorthand**: when a variable has the same name as a field, write `User { name, email, active: true, logins: 0 }`. **Struct update syntax**: `User { email: new_email, ..other }` takes the remaining fields from another instance; note that this moves any non-Copy fields (like `String`s) out of `other`.

Two other shapes exist. **Tuple structs** have a name but unnamed fields (`struct Rgb(u8, u8, u8);`), useful to give a distinct type to a plain tuple: an `Rgb` and a `Point3(u8, u8, u8)` cannot be mixed up even though their contents match. **Unit-like structs** have no fields at all (`struct AlwaysEqual;`) and are used to implement traits on a type that holds no data. Structs usually **own** their data (`String` rather than `&str`), so an instance is valid for as long as it exists; holding references requires lifetimes (chapter 10).

## How

- `struct Name { field: Type, ... }`; create with `Name { field: value, ... }`.
- Field init shorthand: `Name { field }` when a variable has the same name.
- Update syntax: `Name { changed: v, ..old }` (moves non-Copy fields from `old`).
- Tuple structs: `struct Meters(f64);` read with `.0`.
- Unit-like structs: `struct Marker;`.
- Own the data (`String`, `Vec`) unless you need references and lifetimes.
- To print a whole struct with `{:?}`, put `#[derive(Debug)]` on the line above `struct`. `derive` asks the compiler to write standard abilities for you: `Debug` for `{:?}`, `Clone` for `.clone()`, `PartialEq` for `==`, as in `#[derive(Debug, Clone, PartialEq)]`. Lesson 5.2 shows Debug at work, and chapter 10 explains these abilities, called traits.

## Common mistakes

**Forgetting that update syntax moves non-Copy fields.** The source becomes partially unusable.

**Using `&str` fields to avoid allocating.** You then need lifetimes. Own the data with `String` at first.

**Plain tuples for meaningful data.** `(f64, f64)` could be anything; a named struct or tuple struct documents itself.

## Key points

- Structs group named fields; the whole instance is mutable or not.
- Field init shorthand and update syntax cut repetition (update moves non-Copy fields).
- Tuple structs give distinct types to tuples; unit structs have no fields.
- Structs normally own their data.
