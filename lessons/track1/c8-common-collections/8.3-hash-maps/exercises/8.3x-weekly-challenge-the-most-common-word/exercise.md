# Weekly challenge: The most common word

This challenge mixes chapter 8: a HashMap of counts, String and &str, and a Vec.

Write counts(text) and most_common(text).

Specification:
- Words are separated by whitespace and compared in lower case.
- counts returns a HashMap<String, usize> of word to count.
- most_common returns Some((word, count)) for the most frequent word, or None for an empty text. For a tie, return the word that comes first alphabetically.

Examples:
- most_common("the cat The dog") returns Some(("the".to_string(), 2))
- most_common("b a") returns Some(("a".to_string(), 1))

Edge cases: most_common("") returns None.

## Hints

- entry(key).or_insert(0) gives a &mut to the count; add 1 through *count += 1.
- Loop over counts(text) and keep the best (word, count) in an Option.
- A pair is better if its count is higher, or equal with a word that is smaller (word < other).

## Explanation

entry().or_insert() is the idiomatic counter: one lookup that inserts when missing. A HashMap has no order, so the tie-break has to be explicit or the answer would change from run to run.
