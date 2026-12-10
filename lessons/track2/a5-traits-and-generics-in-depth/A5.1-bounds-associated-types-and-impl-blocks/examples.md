# Examples for A5.1

## Worked example: Generic over anything iterable

Taking IntoIterator instead of &[T] lets callers pass vectors, arrays, sets, iterators or references to any of them. I::Item refers to the associated type, and bounds on it go in the where clause.

## Example 1: Generic over anything iterable, with a conditional impl and a blanket impl

`total` accepted a Vec, an array, a range and a set because all implement `IntoIterator<Item = u32>`. `join_all` needed only displayable items, expressed through the associated type in a `where` clause. `largest` exists only for comparable, displayable pairs, and the blanket impl gave `shout` to every type that implements Display, including `&str` and integers.

## Example 2: Too narrow a bound forces conversions on callers

`&Vec<u32>` rejects an array reference (the compiler says it expected `&Vec<u32>` and found an array), so callers must allocate a Vec just to call the function. Taking `impl IntoIterator<Item = u32>` (or at least `&[u32]`) accepts arrays, vectors, ranges and iterator chains directly.
