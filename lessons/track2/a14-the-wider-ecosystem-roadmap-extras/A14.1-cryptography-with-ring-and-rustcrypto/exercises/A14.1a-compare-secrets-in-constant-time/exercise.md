# Compare secrets in constant time

Write the two small helpers every crypto-adjacent codebase has: hex encoding for digests, and a comparison that doesn't leak timing.

Specification:
- to_hex(bytes: &[u8]) -> String returns lower-case hex, two characters per byte.
- from_hex(text: &str) -> Option<Vec<u8>> parses hex (upper or lower case); None for an odd length or a non-hex character.
- constant_time_eq(a: &[u8], b: &[u8]) -> bool returns whether the slices are equal. If the lengths differ return false; otherwise look at every byte, combining the differences with | (OR) and ^ (XOR), and never return early.

Examples:
- to_hex(&[0, 15, 255]) returns "000fff"
- from_hex("DEADbeef") returns Some(vec![0xde, 0xad, 0xbe, 0xef])
- constant_time_eq(b"token", b"token") is true

Edge cases: from_hex("abc") and from_hex("zz") are None; two empty slices are equal.

## Hints

- format!("{b:02x}") prints one byte as two hex digits.
- u8::from_str_radix(pair, 16) parses two hex digits; collecting Option values gives None if any pair fails.
- XOR is 0 only for equal bytes; OR-ing every XOR into one accumulator means the loop always runs to the end.

## Explanation

Comparing a secret (an API token, an HMAC tag) with == can stop at the first different byte, so an attacker timing many requests can learn the secret byte by byte. Crates like subtle and ring's constant_time module do this properly; the point here is to recognise the pattern and never write the early-exit version.
