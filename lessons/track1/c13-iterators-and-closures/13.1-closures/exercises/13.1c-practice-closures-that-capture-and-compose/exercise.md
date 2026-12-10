# Practice: Closures that capture and compose

Write make_adder(n), compose(f, g) and apply_n(f, x, times).

Specification:
- make_adder(n: i32) returns a closure that adds n to its argument (impl Fn(i32) -> i32).
- compose(f, g) returns a closure that computes g(f(x)).
- apply_n(f, x, times) applies f to x that many times and returns the result.

Examples:
- make_adder(5)(10) returns 15
- compose(make_adder(1), |x| x * 10)(4) returns 50
- apply_n(|x| x * 2, 1, 10) returns 1024

Edge cases: apply_n with times = 0 returns x unchanged.

## Hints

- move makes the closure own n, so it can outlive make_adder.
- impl Fn(i32) -> i32 in the return type hides the closure's real type.
- apply_n is a plain loop: start with x and replace it with f(value) times times.

## Explanation

Closures capture what they use, and move transfers that into the closure so returning it is safe. Returning impl Fn avoids boxing; inside, a for loop applies the function n times.
