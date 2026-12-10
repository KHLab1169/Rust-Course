# Rewrite loops as chains

Rewrite three loops as iterator chains: the sum of squares of odd numbers below 100, the longest word in a sentence, and a Vec of the lengths of each word.

## Hints

- (1..100).filter(|n| n % 2 == 1).map(|n| n * n).sum::<u32>()
- split_whitespace().max_by_key(|w| w.len()) finds the longest word.
- map(|w| w.len()).collect::<Vec<_>>() gives the lengths.

## Explanation

max_by_key returns the last maximum when there is a tie. Chains read as a description of what you want, which makes them easier to review than index-based loops.

## Checklist

- Rewrite three loops as iterator chains: the sum of squares of odd numbers below 100, the longest word in a sentence, and a Vec of the lengths of each word
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
