# Last word

Write last_word(s) that returns the last word of a sentence, as a slice of it.

Specification:
- s is a &str; return a &str that borrows from it.
- Words are separated by single spaces.
- main is written for you: it prints the last word of "the quick brown fox" and of a single word.

Examples:
- last_word("the quick brown fox") returns "fox"
- last_word("rust") returns "rust"

Edge cases: last_word("") returns "".

## Hints

- Walk the bytes like first_word: for (i, &byte) in s.as_bytes().iter().enumerate().
- Each time you see a space (b' '), remember i + 1: the next word starts there.
- After the loop, &s[start..] is the last word; with no space at all, start is still 0 and you get the whole string.

## Explanation

Slicing by byte index is safe here because a space is a single byte. Remembering i instead of i + 1 keeps the space in the answer: " fox" looks almost right when printed. Slicing in the middle of a multi-byte character such as é panics, which is why Chapter 8 introduces chars().
