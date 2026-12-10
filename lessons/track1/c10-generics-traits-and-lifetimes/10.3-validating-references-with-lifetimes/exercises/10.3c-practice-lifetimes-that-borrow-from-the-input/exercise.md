# Practice: Lifetimes that borrow from the input

Write longest_line(text) and a small word splitter that both return slices of their input.

Specification:
- longest_line<'a>(text: &'a str, default: &'a str) -> &'a str returns the longest line (first on ties), or default when text has no non-empty line. Both inputs share the lifetime 'a.
- pub struct Words<'a> { rest: &'a str } with Words::new(text) and next_word(&mut self) -> Option<&'a str> that returns the next whitespace-separated word, or None at the end.

Examples:
- longest_line("tea\nbiscuits\njam", "-") returns "biscuits"
- Words::new("  a bb  ccc ") gives "a", "bb", "ccc", then None

Edge cases: the returned words must stay usable after the Words value is dropped (they borrow the text, not the splitter).

## Hints

- The 'a on both inputs and the output says: the result points into one of them.
- In next_word, return Option<&'a str>, not Option<&str>, so the word borrows the text rather than &mut self.
- trim_start, find(char::is_whitespace) and split_at do the cutting.

## Explanation

Lifetimes describe which input a returned reference comes from; with two reference inputs the compiler can't guess, so you write 'a. Tying next_word's result to 'a (the text) instead of to &mut self is what lets the words outlive the splitter, which the last test checks; with the elided lifetime it wouldn't compile.
