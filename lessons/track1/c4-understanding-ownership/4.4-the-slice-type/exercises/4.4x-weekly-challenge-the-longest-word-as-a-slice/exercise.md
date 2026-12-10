# Weekly challenge: The longest word, as a slice

This challenge mixes chapter 4: borrowing a &str and returning a slice of it, like first_word in lesson 4.4.

Write longest_word(text) that returns the longest word in text as a slice of text (no new String).

Specification:
- Words are separated by single spaces.
- If several words tie, return the first.

Examples:
- longest_word("the quick brown fox") returns "quick"
- longest_word("hi") returns "hi"

Edge cases: an empty text returns "".

## Hints

- Walk the bytes with for (i, &item) in bytes.iter().enumerate(), as first_word does.
- Remember where the current word started; at each space, compare i - start with the best length so far.
- After the loop, the last word has no space after it: compare it too. Slices like &text[start..i] borrow from text.

## Explanation

Returning &str tied to the input means the caller gets a view into its own text, with no allocation. The last word is the classic miss: it is only finished by the end of the text, not by a space.
