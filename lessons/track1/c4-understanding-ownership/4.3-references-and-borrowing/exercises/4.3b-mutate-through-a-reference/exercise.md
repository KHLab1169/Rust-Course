# Mutate through a reference

Write shout(s: &mut String) that turns the string into upper case and adds "!". Then show the compile error you get when you hold a shared reference while calling it, and fix the order.

## Hints

- *s = s.to_uppercase(); replaces the contents; then s.push('!').
- Create let r = &text; then call shout(&mut text); then use r, and read the error.
- Use r before the mutable borrow and the error disappears.

## Explanation

The * in *s = ... writes through the reference to the String itself. Moving the last use of r earlier is usually the right fix; the borrow checker cares about where references are used, not where they are declared.

## Checklist

- Write shout(s: &mut String) that turns the string into upper case and adds "!"
- Then show the compile error you get when you hold a shared reference while calling it, and fix the order
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
