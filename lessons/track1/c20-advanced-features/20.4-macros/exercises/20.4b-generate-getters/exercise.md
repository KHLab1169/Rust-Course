# Generate getters

Write a macro getters! that, given a struct name and a list of field: Type pairs, generates the struct and a getter method for each field.

Specification:
- getters!(Name { field: Type, ... }) generates pub struct Name with those fields, and an impl block with pub fn field(&self) -> &Type for each one.
- A trailing comma after the last field is allowed.
- Use it to make Config { host: String, port: u16, verbose: bool }.

Examples:
- With c = Config { host: "localhost".into(), port: 8080, verbose: true }, c.host() is "localhost" and *c.port() is 8080.

Edge cases: the macro works for any struct, such as getters!(Point { x: i32, y: i32, }) with a trailing comma.

## Hints

- Match ( $name:ident { $( $field:ident : $ty:ty ),* $(,)? } ).
- Emit pub struct $name { $( $field: $ty ),* } and an impl block.
- Inside the impl, $( pub fn $field(&self) -> &$ty { &self.$field } )*

## Explanation

Macros that generate items remove repetitive boilerplate, but they also make code harder to read and give worse error messages, so use them when the repetition is real. For this exact job a derive macro from a crate is usually nicer.
