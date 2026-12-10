# Examples for 13.2

## Worked example: Iterator chains and a custom iterator

Adaptors like map and filter do nothing until a consuming method such as collect, sum or a for loop pulls values through them. iter borrows items, iter_mut borrows them mutably, and into_iter takes ownership. Implementing next is all it takes to get dozens of adaptor methods for free.

## Example 1: Iterator chains, lazily evaluated

Each chain reads like its description: filter paid orders, map to amounts, sum. The last part shows laziness: creating the `map` ran nothing, and `take(2)` pulled exactly two items through it, so the closure ran only twice even though there are four orders.

## Example 2: Your own iterator gets every adaptor for free

Implementing just `next` gave the type `take`, `find`, `take_while`, `filter`, `sum` and `count`. The sequence is infinite in principle, so adaptors like `take` and `take_while` bound it; `checked_add` with `?` makes the iterator end cleanly instead of overflowing, which is why `count` terminates.
