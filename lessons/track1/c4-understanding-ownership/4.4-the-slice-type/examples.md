# Examples for 4.4

## Worked example: first_word with slices

A slice is a reference to a range inside existing data, so it can never outlive that data, and the String cannot be cleared while a slice into it is in use. Taking &str instead of &String lets one function accept both Strings and literals.

## Example 1: first_word and friends with slices

`first_word` is the book's version: it walks the bytes and returns the slice up to the first space. Because it takes `&str`, it accepted a whole String, a literal and a part of a String. `sum(&[i32])` likewise works on arrays, vectors and sub-slices. "café" has 5 bytes but 4 characters; byte 4 falls inside the two-byte é, so slicing there would panic.

## Example 2: A slice keeps its source borrowed

`word` is a slice pointing into `text`. Clearing the string while `word` is still used would leave it pointing at nothing, so the compiler rejects the program. In languages that return an index instead of a slice, this bug compiles and silently produces wrong results.
