# Practice: A canvas of trait objects

Write a trait Draw and a Screen that holds different kinds of components in one Vec.

Specification:
- trait Draw { fn draw(&self) -> String; fn width(&self) -> usize; }
- Button { label: String } draws as "[label]" and its width is the label length plus 2.
- TextBox { text: String, size: usize } draws as the text padded with spaces (or cut) to exactly size characters, then "|"; its width is size + 1.
- Screen { components: Vec<Box<dyn Draw>> } has render(&self) -> String (each draw on its own line, joined with \n) and widest(&self) -> usize (0 when empty).

Examples:
- Button { label: "OK" }.draw() is "[OK]"
- TextBox { text: "hi", size: 4 }.draw() is "hi  |"

## Hints

- Box<dyn Draw> lets one Vec hold Buttons and TextBoxes together.
- {cut:<width$} pads text on the right to width characters.
- Calls on a trait object go through a vtable to the right type's method.

## Explanation

Trait objects give run-time polymorphism: Screen doesn't know or care which types it holds, and new components can be added without touching it. The cost is a pointer and an indirect call, which is why generics are preferred when all items share one type.
