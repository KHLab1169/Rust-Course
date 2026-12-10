# Examples for 6.1

## Worked example: Messages and Option

Each variant can carry its own kind of data, so one type covers several shapes. Option<T> is either Some(value) or None, and because Option<i32> is a different type from i32, the compiler makes you deal with the missing case before you can use the number.

## Example 1: Variants with different data, and Option instead of null

Each variant holds different data, yet all are one type, so they fit in one array and one method handles them all. `find_user` returns `Option` instead of a null; the caller decides what a missing user means, here with `unwrap_or`.

## Example 2: An Option is not the value inside it

You cannot multiply an `Option<u32>` as if it were a number, because it might be `None`. The compiler refuses until you handle the missing case, for example with a `match` that has a `Some(p)` arm and a `None` arm, or with `price.unwrap_or(0) * 115 / 100`. This is the check that eliminates null-pointer crashes.
