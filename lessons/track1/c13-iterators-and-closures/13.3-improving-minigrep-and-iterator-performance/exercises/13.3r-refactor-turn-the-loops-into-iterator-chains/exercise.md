# Refactor: Turn the loops into iterator chains

These three functions work and their tests pass, but each is a loop with a running list, total or counter.

Clean up:
- evens_squared: filter, map and collect.
- total_len: map and sum.
- count_long: filter and count.

The tests check the behaviour stays the same, and a last check makes sure no push, += or for loop is left.

## Hints

- nums.iter() gives references; filter's closure gets a reference to that, so *n % 2 == 0 reads the number.
- map(|w| w.len()).sum() adds the lengths; Rust knows the sum's type from the return type.
- filter(|w| w.len() >= min).count() counts the matches without a mut counter.

## Explanation

Each chain names its steps: keep these, change them, gather them. There is no mutable state to get wrong, and an off-by-one in a counter simply can't happen.
