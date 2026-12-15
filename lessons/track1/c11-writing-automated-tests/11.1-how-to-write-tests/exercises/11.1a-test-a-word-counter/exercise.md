# Test a word counter

This time you write the tests. The grader supplies word_count and runs your tests against it and against four versions with a planted bug. Your tests must pass on the correct code and fail on every buggy one.

Specification of word_count(s: &str) -> usize:
- It returns the number of words in s, where words are separated by any whitespace: spaces, tabs or newlines.
- Extra whitespace doesn't add words, and an empty string has none.

What to write:
- A #[cfg(test)] mod tests block with use super::*; and four #[test] functions: normal text, extra spaces, an empty string, and text with newlines.
- Give each assert_eq! a third argument, a message saying what the test checks, so a failure explains itself.
- Don't write word_count itself: the grader supplies it.

Examples: "the quick brown fox" has 4 words, "  a   b " has 2, "" has 0, and "one\ntwo\n\nthree" has 3.

## Hints

- assert_eq!(word_count("the quick brown fox"), 4, "four plain words") checks a value and explains a failure.
- Each of the four situations catches a different bug: think about what a version that splits on single spaces would get wrong.
- Run your tests with cargo test; they should all pass on a correct word_count.

## Explanation

Each test aims at one way word counting goes wrong: splitting on single spaces miscounts extra spaces and treats newlines as part of a word, and a careless empty-string case says 1. The messages matter once a suite grows: "extra spaces should not add words" says what broke without reading the test.
