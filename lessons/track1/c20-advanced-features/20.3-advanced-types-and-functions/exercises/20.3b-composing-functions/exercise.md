# Composing functions

Write compose, which joins two functions into one, and use it to build slugify from trim, lowercase and replace-spaces steps.

Specification:
- fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C returns a function that calls f, then g on f's result.
- fn slugify(s: &str) -> String trims s, turns it into lower case, and joins its words with "-". Build it from three closures, each taking and returning a String, joined with compose.

Examples:
- compose(|x: i32| x + 1, |x: i32| x * 2) applied to 3 gives 8.
- slugify("  Hello Rust World  ") is "hello-rust-world".

Edge cases: several spaces between words give a single "-": slugify("Rust   is  fun") is "rust-is-fun".

## Hints

- The body of compose is move |x| g(f(x)).
- Splitting on whitespace and joining with "-" handles runs of spaces: s.split_whitespace().collect::<Vec<_>>().join("-").
- Compose two at a time: compose(compose(trim, lower), dashes).

## Explanation

Returning impl Fn keeps everything statically dispatched, so the composed function is as fast as writing the steps inline. Each call to compose produces a new, unnameable closure type.
