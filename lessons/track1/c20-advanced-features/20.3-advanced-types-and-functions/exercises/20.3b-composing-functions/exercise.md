# Composing functions

Write fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C and use it to build a slugify function from trim, lowercase and replace-spaces steps.

## Hints

- The body is move |x| g(f(x)).
- Each step can be a closure taking and returning a String.
- Compose two at a time, compose(compose(a, b), c).

## Explanation

Returning impl Fn keeps everything statically dispatched, so the composed function is as fast as writing the steps inline. Each call to compose produces a new, unnameable closure type.

## Checklist

- Write fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C and use it to build a slugify function from trim, lowercase and replace-spaces steps
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
