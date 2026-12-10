# A counter factory

Write make_counter() -> impl FnMut() -> u32 that returns a closure counting 1, 2, 3 each time it is called.

## Hints

- Create let mut count = 0; inside make_counter.
- Return move || { count += 1; count }.
- The caller must store the closure in a mut variable to call it.

## Explanation

Without move, the closure would borrow count, which dies when make_counter returns. With move, each closure owns its own count, which is why two counters are independent.

## Checklist

- Write make_counter() -> impl FnMut() -> u32 that returns a closure counting 1, 2, 3 each time it is called
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
