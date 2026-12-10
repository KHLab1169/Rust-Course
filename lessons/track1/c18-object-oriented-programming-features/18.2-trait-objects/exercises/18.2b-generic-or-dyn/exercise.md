# Generic or dyn

Write the same "render all" function twice, once generic (fn render_all<T: Draw>(items: &[T])) and once with trait objects (fn render_dyn(items: &[&dyn Draw])), then show a call that only the dyn version accepts.

## Hints

- The generic version needs every item to be the same type T.
- Mixing a Button and a Label in one slice only works with &dyn Draw.
- Write the failing generic call as a comment with the error.

## Explanation

Reach for generics when one type per call is enough and speed matters; reach for dyn when a collection must hold mixed types or when you want smaller compiled code.

## Checklist

- Write the same "render all" function twice, once generic (fn render_all<T: Draw>(items: &[T])) and once with trait objects (fn render_dyn(items: &[&dyn Draw]))
- Show a call that only the dyn version accepts
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
