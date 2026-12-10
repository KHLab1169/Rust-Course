# A tokenizer struct

Create struct Words<'a> { text: &'a str } with a method next_word(&mut self) -> Option<&'a str> that returns the next space-separated word and advances.

## Hints

- Trim leading spaces from self.text first; if it is then empty, return None.
- Find the next space with find(' '); split the text there.
- The returned word must have lifetime 'a, the text's lifetime, not the lifetime of &mut self.

## Explanation

Writing Option<&'a str> instead of letting elision tie the result to &mut self means callers can keep the words after the Words value changes or goes away. Chapter 13 turns this into a real Iterator.

## Checklist

- Create struct Words<'a> { text: &'a str } with a method next_word(&mut self) -> Option<&'a str> that returns the next space-separated word and advances
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
