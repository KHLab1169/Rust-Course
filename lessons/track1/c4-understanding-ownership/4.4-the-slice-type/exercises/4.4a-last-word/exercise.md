# Last word

Write last_word(s: &str) -> &str that returns the last word of a sentence. Print it for "the quick brown fox" and with a single word.

## Hints

- Walk the bytes like first_word: for (i, &byte) in s.as_bytes().iter().enumerate().
- Each time you see a space (b' '), remember i + 1: the next word starts there.
- After the loop, &s[start..] is the last word; with no space at all, start is still 0 and you get the whole string.

## Explanation

Slicing by byte index is safe here because a space is a single byte. Slicing in the middle of a multi-byte character such as é panics, which is why Chapter 8 introduces chars().

## Checklist

- Write last_word(s: &str) -> &str that returns the last word of a sentence
- Test it with "the quick brown fox" and with a single word
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
