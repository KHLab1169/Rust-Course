# Mutate through a reference

Write shout(s) that borrows a String mutably, turns it into upper case and adds "!".

Specification:
- s is a &mut String; shout changes it in place and returns nothing.
- After the call, the caller's String is in upper case with one "!" at the end.

Examples:
- With let mut text = String::from("hello");, shout(&mut text) leaves text as "HELLO!".
- "Hi there" becomes "HI THERE!".

Edge cases: an empty String becomes "!".

Then try it out in main: hold a shared reference with let r = &text;, call shout(&mut text), and use r afterwards. Read the error, then fix the order. That part isn't graded.

## Hints

- *s = s.to_uppercase(); replaces the contents; then s.push('!').
- to_uppercase() returns a new String; on its own it changes nothing.
- For the error: use r before the mutable borrow and the error disappears.

## Explanation

The * in *s = ... writes through the reference to the String itself. Calling s.to_uppercase() without storing the result does nothing, and the compiler warns about the unused value. For the error you met in main, E0502, moving the last use of r earlier is usually the right fix: the borrow checker cares about where references are used, not where they are declared.
