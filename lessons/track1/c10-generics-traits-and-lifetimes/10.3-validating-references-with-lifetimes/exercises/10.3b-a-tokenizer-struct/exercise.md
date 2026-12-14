# A tokenizer struct

Write next_word for a Words struct that holds a &str: each call returns the next space-separated word and moves past it.

Specification:
- struct Words<'a> { text: &'a str } is given.
- next_word(&mut self) -> Option<&'a str> skips spaces, returns the next word and keeps the rest of the text for the next call. It returns None when only spaces, or nothing, is left.
- The words borrow from the original text, so they stay usable after the Words value is gone.

Examples:
- For "  borrow  checker rules ", calls return Some("borrow"), Some("checker"), Some("rules"), then None.

Edge cases: an empty text gives None at once; a single word gives that word, then None.

## Hints

- self.text.trim_start() skips the spaces in front.
- t.find(' ') finds where the word ends; unwrap_or(t.len()) handles the last word.
- t.split_at(end) gives (word, rest): return the word and store the rest in self.text.

## Explanation

The return type is Option<&'a str>, not Option<&str> tied to &mut self, so a word borrows from the text, not from the Words value. That's why you can keep the words after the tokenizer is dropped, and call next_word again while still holding earlier words.
