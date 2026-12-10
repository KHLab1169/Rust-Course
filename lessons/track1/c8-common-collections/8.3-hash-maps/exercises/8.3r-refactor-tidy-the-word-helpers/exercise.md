# Refactor: Tidy the word helpers

This code works and its tests pass. Your job is to make it read the way experienced Rust developers write it, without changing what it does.

Clean up:
- Loop over a slice with for w in words, not words.iter().
- Make an empty String with String::new(), not String::from("").

The tests check the behaviour stays the same, and a last check reads your code for the two patterns.

## Hints

- A for loop over a slice reference already borrows each item: for w in words.
- String::new() makes an empty String without a literal.
- In word_lengths, w.to_string() makes the key in one step, so the empty String isn't needed at all.

## Explanation

for w in words and words.iter() do the same thing; the shorter form is what most Rust code uses. String::new() says empty at a glance, and building the key with to_string() removes two lines.
