# Generate getters

Write a macro getters! that, given a struct name and a list of field: Type pairs, generates the struct and a getter method for each field.

## Hints

- Match ( $name:ident { $( $field:ident : $ty:ty ),* } ).
- Emit pub struct $name { $( $field: $ty ),* } and an impl block.
- Inside the impl, $( pub fn $field(&self) -> &$ty { &self.$field } )*

## Explanation

Macros that generate items remove repetitive boilerplate, but they also make code harder to read and give worse error messages, so use them when the repetition is real. For this exact job a derive macro from a crate is usually nicer.

## Checklist

- Write a macro getters! that, given a struct name and a list of field: Type pairs, generates the struct and a getter method for each field
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
