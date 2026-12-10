# should_panic precisely

Write Grade::new(score: u8) that panics with "score above 100" for scores over 100 and "score is zero" for zero. Write two should_panic tests that each check the right message.

## Hints

- Use if score > 100 { panic!("score above 100: {score}") }.
- #[should_panic(expected = "score above 100")] passes if the message contains that text.
- Without expected, a test would also pass if the code panicked for the wrong reason.

## Explanation

The expected text guards against false passes, for example if a refactor made both cases panic with the same message. Prefer Result-returning constructors in real code, but should_panic is how you test panics when you need them.

## Checklist

- Write Grade::new(score: u8) that panics with "score above 100" for scores over 100 and "score is zero" for zero
- Write two should_panic tests that each check the right message
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
