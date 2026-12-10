# Examples for 10.1

## Worked example: largest and a generic Point

T: PartialOrd is a trait bound; without it the compiler cannot know that values of T can be compared with >. When you call largest with i32 and char, the compiler writes a separate copy for each type, so generic code runs as fast as hand-written code.

## Example 1: One largest, many types, and a generic Point

One `largest` handled integers, floats, chars and strings, because all implement `PartialOrd`. `describe` exists for any Point whose coordinates can be displayed, while `distance_from_origin` is only defined for `Point<f64>`; calling it on `ints` would not compile.

## Example 2: Using a capability the bound did not promise

Without a bound, `T` could be any type, including ones that cannot be compared, so `item > best` is rejected; the compiler even suggests adding `T: PartialOrd`. Generic code may only use what its bounds promise, which is why generic Rust code never fails at run time for missing operations.
