# Anagram groups

Write group_anagrams(words) that groups words that are anagrams of each other, such as "listen" and "silent".

Specification:
- words is a &[&str]; return a Vec<Vec<String>>, one inner Vec per group.
- Two words are anagrams when they use the same letters the same number of times, ignoring case.
- Groups and the words inside them can come in any order.

Examples:
- group_anagrams(&["listen", "silent", "enlist", "rust", "trust"]) returns three groups: listen, silent and enlist; rust; trust.

Edge cases: an empty list gives no groups; "Listen" and "silent" are in the same group.

## Hints

- Give each word a key that's the same for all its anagrams: its lowercased letters, sorted.
- Collect the letters with w.to_lowercase().chars().collect::<Vec<char>>(), sort them, and collect them back into a String.
- Group with a HashMap<String, Vec<String>> and entry(key).or_default().push(...); into_values() gives the groups.

## Explanation

Sorting the letters turns "listen", "silent" and "enlist" into the same key, "eilnst", so a HashMap puts them together. The order of into_values() depends on the hashing, which is why the tests sort before comparing.
