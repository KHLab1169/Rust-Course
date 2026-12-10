# An HTML DSL

Write html! so html!(div { p { "Hello" } p { "World" } }) produces the string <div><p>Hello</p><p>World</p></div>. Support nested tags and string literals.

## Hints

- One rule matches a literal and returns it as a String.
- Another matches $tag:ident { $($inner:tt)* } and wraps the inner HTML in the tag.
- Inner content is a sequence of items; handle it with a rule that munches one item at a time: (@items $($rest:tt)*).

## Explanation

The @items rules process the contents one token tree at a time, the tt-munching technique behind most complex macro DSLs. Real crates such as maud and leptos's view! use procedural macros for better errors.

## Checklist

- Write html! so html!(div { p { "Hello" } p { "World" } }) produces the string <div><p>Hello</p><p>World</p></div>
- Support nested tags and string literals
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
