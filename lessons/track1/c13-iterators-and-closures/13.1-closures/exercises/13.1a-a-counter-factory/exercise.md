# A counter factory

Write make_counter() that returns a closure counting 1, 2, 3 each time it is called.

Specification:
- fn make_counter() -> impl FnMut() -> u32 returns a new counter.
- The first call of a counter returns 1, the next 2, and so on.
- Each counter keeps its own count: calling one doesn't change another.

Examples:
- let mut next = make_counter(); then next() returns 1, then 2, then 3

Edge cases: two counters made one after the other both start at 1.

## Hints

- Create let mut count = 0; inside make_counter.
- Return move || { count += 1; count }.
- The caller must store the closure in a mut variable to call it.

## Explanation

Without move, the closure would borrow count, which dies when make_counter returns. With move, each closure owns its own count, which is why two counters are independent.
