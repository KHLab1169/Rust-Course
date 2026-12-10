# Practice: Word frequencies

Write word_counts(text) and top_word(text) using a HashMap.

Specification:
- word_counts returns a HashMap<String, usize> of each word in lower case. Words are separated by whitespace; keep only the letters and digits of each word (c.is_alphanumeric()), so "cat." counts as "cat". Skip words that become empty.
- top_word returns the most frequent word as Option<String>; ties go to the word that comes first alphabetically.

Examples:
- word_counts("The cat. the CAT, the dog!") has the 3, cat 2, dog 1
- top_word("b a b a") returns Some("a")

Edge cases: top_word("") returns None; "--" is not a word.

## Hints

- entry(word).or_insert(0) gives a mutable count to add to.
- Build a clean copy of each word by pushing only the characters where c.is_alphanumeric() is true.
- For top_word, walk the counts keeping the best word so far (an Option<String>, None at first) and its count; a tie goes to the word that is smaller with <.

## Explanation

The entry API does lookup-or-insert in one step. HashMap order is random, so the tie rule must be part of the comparison: a word replaces the best one if its count is higher, or equal with a word that comes first alphabetically.
