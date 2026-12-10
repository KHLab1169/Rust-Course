# Sum part of an array

Write sum(values: &[i32]) -> i32 and use it to add up the whole array [3, 1, 4, 1, 5, 9] and just its first three items.

## Hints

- A slice parameter &[i32] accepts any part of an array or vector.
- Loop with for v in values and add *v, or use values.iter().sum().
- Pass &arr for the whole array and &arr[..3] for the first three.

## Explanation

Writing the parameter as a slice instead of [i32; 6] makes the function work for any length, including an empty slice. total += v works because Rust implements += between i32 and &i32.

## Checklist

- Write sum(values: &[i32]) -> i32 and use it to add up the whole array [3, 1, 4, 1, 5, 9] and just its first three items
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
