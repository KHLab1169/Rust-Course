# Practice: Iterator chains and your own iterator

Write sum_of_odd_squares(values), top_names(scores, min) and an iterator Collatz.

Specification:
- sum_of_odd_squares returns the sum of the squares of the odd numbers, using iterator adaptors (no for loop).
- top_names(scores: &[(&str, u32)], min: u32) returns the names with a score of at least min, highest score first; equal scores keep their original order.
- Collatz::new(n) is an iterator over the Collatz sequence starting at n and ending with 1 (included). Implement Iterator with type Item = u64.

Examples:
- sum_of_odd_squares(&[1, 2, 3]) returns 10
- Collatz::new(6).collect::<Vec<_>>() is [6, 3, 10, 5, 16, 8, 4, 2, 1]

Edge cases: Collatz::new(1) gives just [1]; negative odd numbers count as odd.

## Hints

- filter then map then sum, with no loop.
- sort_by_key is stable, so equal scores keep their order; std::cmp::Reverse(score) sorts highest first.
- In next, return the current value and work out the following one; after 1 there is nothing more.

## Explanation

In Rust, -3 % 2 is -1, so v % 2 == 1 misses negative odd numbers. Implementing just next gives Collatz every iterator method for free: count, max, take, filter and the rest.
