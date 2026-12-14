# Length and the string back

Write calculate_length(s) that takes ownership of a String and returns it together with its length, so the caller can keep using the string.

Specification:
- s is a String; return a (String, usize): the same String, unchanged, and its length in bytes.
- main is written for you: it gets the string back and prints both.

Examples:
- calculate_length(String::from("ownership")) returns (String::from("ownership"), 9)

Edge cases: an empty String has length 0, and spaces count: "  padded  " is 10 bytes long and comes back with its spaces.

## Hints

- s.len() gives the length in bytes.
- Compute the length before you move s into the tuple.
- In main, destructure with let (s, len) = calculate_length(s);

## Explanation

This works, but notice how awkward it is to thread the String back out: the function has to hand back what it was given just so the caller can keep it. In the next lesson the same function becomes fn calculate_length(s: &String) -> usize.
