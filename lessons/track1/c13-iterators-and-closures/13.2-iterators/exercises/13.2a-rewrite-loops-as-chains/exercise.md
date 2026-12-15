# Rewrite loops as chains

The three functions in the starter work, but each is a loop with a running total or list. Rewrite each one as an iterator chain.

Specification:
- fn sum_odd_squares() -> u32 returns the sum of the squares of the odd numbers below 100.
- fn longest_word(s: &str) -> Option<&str> returns the longest word in s, or None when there are no words.
- fn word_lengths(s: &str) -> Vec<usize> returns the length of each word, in order.
- Words are separated by whitespace.
- When you are done, no for loop, push or += is left.

Examples:
- sum_odd_squares() returns 166650.
- longest_word("a bbb cc") returns Some("bbb"), and word_lengths("a bbb cc") returns vec![1, 3, 2].

Edge cases: longest_word("") is None and word_lengths("") is empty. When two words tie for longest, either may be returned.

## Hints

- (1..100).filter(|n| n % 2 == 1).map(|n| n * n).sum::<u32>()
- split_whitespace().max_by_key(|w| w.len()) finds the longest word.
- map(|w| w.len()).collect::<Vec<_>>() gives the lengths.

## Explanation

max_by_key returns the last maximum when there is a tie. Chains read as a description of what you want, which makes them easier to review than index-based loops.
