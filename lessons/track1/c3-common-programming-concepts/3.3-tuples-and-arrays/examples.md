# Examples for 3.3

## Worked example: Tuples and arrays

An array's length is part of its type, [i32; 5], so it never grows; use a Vec (Chapter 8) when you need that. Indexing past the end with months[10] panics at run time instead of reading random memory, which is one of Rust's safety guarantees.

## Example 1: Tuples and arrays together

The tuple mixes a string, a float and a char, read both by destructuring and with `.1`. The loop keeps the lowest and highest reading so far, starting from the first reading rather than 0. `[[0u8; 3]; 2]` builds a 2×3 grid, and `enumerate` hands out each position with its value; `*t` reads the number the reference points to.

## Example 2: Out-of-bounds indexing panics instead of reading garbage

The program panicked at the indexing line with a message naming the index and the length, and stopped before reading memory it does not own. In C the same mistake could silently read whatever happens to follow the array; Rust's bounds check turns it into a clear, immediate failure.
