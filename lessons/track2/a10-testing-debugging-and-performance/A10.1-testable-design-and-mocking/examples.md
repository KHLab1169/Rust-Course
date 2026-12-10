# Examples for A10.1

## Worked example: Injecting a clock and a mailer

The real program passes a system clock and an SMTP mailer; tests pass a fixed clock and a spy that records calls. Implementing the trait for &SpyMailer lets the test keep ownership of the spy and inspect it afterwards. Crates like mockall generate such mocks, but hand-written fakes are often clearer.

## Example 1: Injecting a clock and a mailer

The reminder logic never touches a real clock or mail server, so each test sets up exactly the situation it needs: a time of day, a mailer that records what was sent, and a mailer that fails for one address. The fake uses `RefCell` to record calls through `&self`, the same signature the real mailer would have.

## Example 2: Deterministic randomness through injection

Because `play` takes any `Dice`, a seeded generator makes runs reproducible and a scripted fake makes rare cases (two sixes in a row) trivial to test. In real code the trait would wrap `rand::Rng`, with `StdRng::seed_from_u64` in tests.
