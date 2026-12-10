# Pig Latin

Write pig_latin(word: &str) -> String: words starting with a consonant move the first letter to the end and add "ay" (first becomes irst-fay); words starting with a vowel add "-hay" (apple becomes apple-hay).

## Hints

- Get the first char with word.chars().next().
- Check vowels with matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u').
- &word[c.len_utf8()..] is the rest of the word, safely, even for accented letters.

## Explanation

Using c.len_utf8() instead of 1 is what keeps "élan" from panicking, because é is two bytes. This is the book's own suggested exercise for the chapter.

## Checklist

- Write pig_latin(word: &str) -> String: words starting with a consonant move the first letter to the end and add "ay" (first becomes irst-fay); words starting with a vowel add "-hay" (apple becomes apple-hay)
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
