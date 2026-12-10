# Warm-up: Count the letters

A warm-up for the next problem: count things with a HashMap and the entry API.

Write letter_counts(word) that returns a HashMap from each character in word to how many times it appears. Upper and lower case are different characters.

Examples:
- letter_counts("aab") has 'a' => 2 and 'b' => 1
- letter_counts("Aa") has 'A' => 1 and 'a' => 1

Edge cases: letter_counts("") is an empty map.

## Hints

- Start with an empty map: let mut counts = HashMap::new(); then loop with for c in word.chars().
- counts.entry(c).or_insert(0) gives the count for c, putting in 0 first if c is new.
- or_insert returns a mutable reference, so add one through it: *counts.entry(c).or_insert(0) += 1;. End with counts.

## Explanation

entry finds the slot for a key, or_insert fills it the first time, and the * changes the number inside the map. The next problem does the same with words instead of letters, after splitting and lowercasing the text.
