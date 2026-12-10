# Deterministic randomness

Write a shuffle-based function pick_winners(names: &[&str], n: usize, rng: &mut impl rand::Rng) -> Vec<String>, and test it with a seeded StdRng so the result is repeatable.

## Hints

- use rand::seq::SliceRandom; names.choose_multiple(rng, n)
- In tests, StdRng::seed_from_u64(42) gives the same sequence every run.
- Check properties too, such as no duplicates and the right count.

## Explanation

Passing the random number generator in, instead of calling thread_rng inside, is dependency injection again. Seeded tests stay reproducible, so a failure in CI can be replayed locally.

## Checklist

- Write a shuffle-based function pick_winners(names: &[&str], n: usize, rng: &mut impl rand::Rng) -> Vec<String>, and test it with a seeded StdRng so the result is repeatable
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
