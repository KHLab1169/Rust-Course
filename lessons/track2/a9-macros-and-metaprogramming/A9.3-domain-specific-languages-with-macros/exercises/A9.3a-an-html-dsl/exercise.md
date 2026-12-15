# An HTML DSL

Write html! so html!(div { p { "Hello" } p { "World" } }) produces the string <div><p>Hello</p><p>World</p></div>. Support nested tags and string literals.

Specification:
- html!("text") is the String "text".
- html!(tag { ... }) is "<tag>", then the HTML of everything inside the braces, then "</tag>".
- Inside a tag, any mix of string literals and tags, one after another, is allowed.

Examples:
- html!(ul { li { "a" } li { "b" } }) is "<ul><li>a</li><li>b</li></ul>".

Edge cases: an empty tag such as html!(br {}) is "<br></br>". Text and tags can mix: html!(p { "a " b { "bold" } " c" }) is "<p>a <b>bold</b> c</p>".

## Hints

- One rule matches a literal and returns it as a String.
- Another matches $tag:ident { $($inner:tt)* } and wraps the inner HTML in the tag, with stringify!($tag) for its name.
- Handle the inner items with rules that munch one item at a time: (@items), (@items $text:literal $($rest:tt)*) and (@items $tag:ident { ... } $($rest:tt)*).

## Explanation

The @items rules process the contents one token tree at a time, the tt-munching technique behind most complex macro DSLs. Real crates such as maud and leptos's view! use procedural macros for better errors.
