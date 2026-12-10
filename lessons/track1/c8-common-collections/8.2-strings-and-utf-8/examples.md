# Examples for 8.2

## Worked example: Strings are UTF-8 bytes

A String is a growable vector of UTF-8 bytes. Some characters take more than one byte, so s[0] would be ambiguous and Rust refuses it. Slicing with byte ranges works but panics if the range cuts a character in half. Decide whether you want bytes or chars and ask for them explicitly.

## Example 1: Building strings and counting the right units

`+` moved `first` and reused its buffer, and `format!` combined everything readably without moving anything. The table shows why indexing is refused: "café" is 5 bytes but 4 characters, the crab takes 4 bytes, and each Japanese character 3. Character-aware methods (`chars`, `to_uppercase`, `replace`) handle UTF-8 correctly.

## Example 2: Strings cannot be indexed by position

The compiler refuses `greeting[0]` and explains that `String` cannot be indexed by an integer. Because characters can span several bytes, there is no single correct answer, so Rust makes you choose: `greeting.chars().next()` for the first character, `greeting.as_bytes()[0]` for the first byte, or `&greeting[0..1]` for a slice of the first byte.
