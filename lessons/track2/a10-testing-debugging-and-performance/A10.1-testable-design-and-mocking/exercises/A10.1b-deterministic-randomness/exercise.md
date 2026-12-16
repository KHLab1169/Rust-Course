# Deterministic randomness

Write a shuffle-based function pick_winners(names: &[&str], n: usize, rng: &mut impl rand::Rng) -> Vec<String>, and test it with a seeded StdRng so the result is repeatable.

The checks can't load the rand crate, so here the random numbers come from a function you are given. Then, in your own project, write pick_winners with rand around it, or with rand's own choose_multiple.

Specification:
- fn pick_with(names: &[&str], n: usize, below: &mut impl FnMut(usize) -> usize) -> Vec<String> returns n different entries of names, in any order.
- below(k) gives a random number from 0 up to k - 1. It is your only source of randomness, and k must be at least 1.

Examples:
- pick_with(&["ana", "bo", "cy"], 2, ...) gives two of the three names, never the same one twice.

Edge cases: when n is larger than the number of names, everyone wins. With n = 0, or no names, the result is empty. The same random numbers give the same winners.

## Hints

- Copy the names into a Vec, and remove each winner from it, so nobody can be picked twice.
- swap_remove(i) removes an item in one step by moving the last one into its place.
- In your project, with rand 0.9 (cargo add rand@0.9): the closure |k| rng.random_range(0..k) is your below. In tests, StdRng::seed_from_u64(42) gives the same sequence every run.

## Explanation

Passing the random number generator in, instead of calling rand::rng inside, is dependency injection again. Seeded tests stay reproducible, so a failure in CI can be replayed locally.

## Checklist

- In your project, pick_winners takes rng: &mut impl rand::Rng, and is tested with a seeded StdRng
- The same seed gives the same winners
- Tests also check that there are no duplicates, and the right number of winners
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
