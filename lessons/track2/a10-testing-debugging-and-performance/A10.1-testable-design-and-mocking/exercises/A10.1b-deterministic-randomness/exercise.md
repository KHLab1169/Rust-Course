# Deterministic randomness

Write a shuffle-based function pick_winners(names: &[&str], n: usize, rng: &mut impl rand::Rng) -> Vec<String>, and test it with a seeded StdRng so the result is repeatable.

## Hints

- With rand 0.9 (cargo add rand@0.9): use rand::seq::IndexedRandom; names.choose_multiple(rng, n)
- In tests, StdRng::seed_from_u64(42) gives the same sequence every run.
- Check properties too, such as no duplicates and the right count.

## Explanation

Passing the random number generator in, instead of calling rand::rng inside, is dependency injection again. Seeded tests stay reproducible, so a failure in CI can be replayed locally.

## Checklist

- Write a shuffle-based function pick_winners(names: &[&str], n: usize, rng: &mut impl rand::Rng) -> Vec<String>, and test it with a seeded StdRng so the result is repeatable
- The same seed gives the same winners
- Tests also check that there are no duplicates, and the right number of winners
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
