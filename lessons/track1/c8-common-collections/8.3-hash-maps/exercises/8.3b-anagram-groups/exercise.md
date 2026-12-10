# Anagram groups

Write group_anagrams(words: &[&str]) -> Vec<Vec<String>> that groups words that are anagrams of each other, such as "listen" and "silent".

## Hints

- The key for a word is its letters sorted, for example "eilnst".
- Turn a word into a sorted key with let mut c: Vec<char> = w.chars().collect(); c.sort();
- Use a HashMap<String, Vec<String>> and return its values.

## Explanation

Choosing a good key is the whole trick with hash maps. into_values consumes the map and hands you the groups without copying them.

## Checklist

- Write group_anagrams(words: &[&str]) -> Vec<Vec<String>> that groups words that are anagrams of each other, such as "listen" and "silent"
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
