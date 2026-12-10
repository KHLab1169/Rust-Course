# The Rust testing toolbox

Go beyond #[test]: property-based tests with proptest, snapshot tests with insta, fuzzing with cargo-fuzz, coverage with cargo-llvm-cov, mutation testing with cargo-mutants and faster runs with cargo-nextest, and know which one answers which question.

## Idea

`#[test]` with `assert_eq!` checks examples you thought of. The rest of the toolbox finds the cases you didn't. **Property-based testing** (the **proptest** crate) states a rule for every input, such as "decoding an encoding gives back the original", then generates hundreds of inputs and **shrinks** any failure to the smallest one. **Snapshot testing** (**insta**) stores a known-good output, such as a formatted report, and shows a readable diff when it changes. **Fuzzing** (**cargo-fuzz**) feeds random and mutated bytes into a parser for minutes or hours, looking for panics.

Two more tools measure the tests themselves. **Coverage** (**cargo llvm-cov**) shows which lines no test ran. **Mutation testing** (**cargo mutants**) changes your code (flips a `<`, replaces a return value) and reports every change that no test noticed: a stricter measure than coverage, because a line can be covered by a test that asserts nothing about it. **cargo nextest** runs tests faster, one process per test, with retries that expose flaky tests.

A QA engineer's value is knowing which question each tool answers, and picking the cheapest one that answers yours.

## How

- proptest: `proptest! { #[test] fn p(s in "[a-z]{0,20}") { prop_assert_eq!(...) } }`; regressions saved in `proptest-regressions/`.
- insta: `insta::assert_snapshot!(report)`; review changes with `cargo insta review`.
- cargo-fuzz: `cargo fuzz init`, `cargo fuzz run target` (nightly).
- Coverage: `cargo llvm-cov --html`. Mutants: `cargo mutants`. Faster runs: `cargo nextest run`.
- Good first properties: round trips, invariants, and agreement with a slow but obviously correct version.

## Common mistakes

**Treating coverage as the goal.** 100% coverage with weak assertions catches little; mutants show it.

**Random tests without a seed or shrinking.** A failure you can't reproduce is a failure you can't fix.

**Snapshots nobody reviews.** Accepting every change with `cargo insta accept` turns them into rubber stamps.

**Properties that restate the code.** Test a rule (round trip, invariant, oracle), not the same formula twice.

## Key points

- proptest: rules for all inputs, with shrinking and saved regressions.
- insta: readable diffs of known-good output; fuzzing: panics in parsers.
- Coverage finds untested lines; mutation testing finds weak tests.
- Choose the tool by the question you need answered.
