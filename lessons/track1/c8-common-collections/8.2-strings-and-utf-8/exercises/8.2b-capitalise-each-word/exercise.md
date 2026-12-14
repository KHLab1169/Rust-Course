# Capitalise each word

Write title_case(s) that capitalises the first letter of every word and lowercases the rest.

Specification:
- s is a &str; return a String with the words separated by single spaces.
- Words are separated by any whitespace in s.

Examples:
- title_case("hELLO wORLD") returns "Hello World"
- title_case("hELLO wORLD from rust") returns "Hello World From Rust"

Edge cases: extra spaces between words disappear: title_case("a  b") is "A B"; title_case("") is "".

## Hints

- s.split_whitespace() gives the words, skipping any run of spaces.
- c.to_uppercase() and c.to_lowercase() give iterators (one letter can become several), so loop over them and push each.
- Push a space before every word except the first.

## Explanation

to_uppercase returns an iterator because some letters change length: the German ß becomes SS. split(' ') would turn two spaces into an empty word, so the output would keep the double space; split_whitespace skips it.
