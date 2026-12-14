# Sum part of an array

Write sum(values) that adds up a slice of numbers, so it works for a whole array or just part of it.

Specification:
- values is a &[i32]; return the total as an i32.
- main is written for you: it adds up the whole array [3, 1, 4, 1, 5, 9] and just its first three items.

Examples:
- sum(&[3, 1, 4, 1, 5, 9]) returns 23
- sum(&arr[..3]) for that array returns 8

Edge cases: an empty slice adds up to 0, and negative numbers count: sum(&[-2, 5]) is 3.

## Hints

- A slice parameter &[i32] accepts any part of an array or vector.
- Start a total at 0, loop with for v in values, and add each v.
- In main, &arr is the whole array and &arr[..3] the first three.

## Explanation

Writing the parameter as a slice instead of [i32; 6] makes the function work for any length, including an empty slice. total += v works because Rust implements += between i32 and &i32. A loop over 0..values.len() - 1 misses the last item, and panics for an empty slice, because 0 - 1 doesn't fit in a usize.
