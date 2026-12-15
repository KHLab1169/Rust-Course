# Generic or dyn

Write the same "render all" function twice: once generic, and once with trait objects. Then show a call that only the dyn version accepts.

Specification:
- trait Draw { fn draw(&self) -> String; } is written for you, with Button(&'static str), which draws as "[text]", and Label(&'static str), which draws as its text.
- fn render_all<T: Draw>(items: &[T]) -> Vec<String> returns each item's drawing, in order.
- fn render_dyn(items: &[&dyn Draw]) -> Vec<String> does the same for a slice of trait objects.
- In main, add a comment with a call that mixes a Label and a Button, which only render_dyn accepts, and the compiler's error for render_all.

Examples:
- render_all(&[Button("Save"), Button("Quit")]) is ["[Save]", "[Quit]"].
- render_dyn(&[&Label("Name:"), &Button("OK")]) is ["Name:", "[OK]"].

Edge cases: an empty slice gives an empty Vec from either function.

## Hints

- Both bodies are the same: items.iter().map(|i| i.draw()).collect().
- The generic version needs every item to be the same type T.
- Mixing a Button and a Label in one slice only works with &dyn Draw.

## Explanation

Reach for generics when one type per call is enough and speed matters; reach for dyn when a collection must hold mixed types or when you want smaller compiled code.
