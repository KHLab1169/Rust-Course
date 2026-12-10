# Practice: Smallest and largest

Write min_max(values) that takes an array of five readings and returns a tuple (smallest, largest).

Specification:
- values has the type [i32; 5].
- Return (min, max) as a tuple of two i32 values.
- Use a loop over the array; don't sort it.

Examples:
- min_max([3, -1, 7, 0, 7]) returns (-1, 7)

Edge cases: all equal values return (v, v); negative numbers work.

## Hints

- Start both low and high at values[0], not at 0.
- for v in values loops over the array by value (i32 is Copy).
- Return the tuple as the last expression: (low, high).

## Explanation

Starting from the first element instead of 0 is what makes all-negative or all-positive arrays work. A fixed-size array type documents that exactly five readings are expected; the compiler rejects any other length.
