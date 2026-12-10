# Property-based testing

Describe properties that must hold for all inputs, let proptest generate and shrink failing cases, write round-trip and oracle properties, and keep regression files.

## Idea

Example-based tests check the cases you thought of. **Property-based tests** state something that must hold for **all** inputs, and a library generates hundreds of random inputs to try to break it. In Rust, **proptest** is the standard: inside `proptest! { #[test] fn name(x in strategy) { ... } }`, a **strategy** describes the inputs (`0..100u32`, `any::<String>()`, `"[a-z]{1,8}"` regex strings, `prop::collection::vec(any::<u8>(), 0..50)`), and `prop_assert!` checks the property.

When a case fails, proptest **shrinks** it: it simplifies the input step by step while it still fails, then reports the **minimal** failing case (often an empty string or a single number), which makes the bug obvious. Failing seeds are saved to `proptest-regressions/` so the case is re-run on every future test run; commit that folder.

Useful property shapes: **round-trip** (`decode(encode(x)) == x`, perfect for parsers and serializers), **oracle** (your fast implementation agrees with a slow obvious one), **invariants** (output is sorted, length is preserved, no item lost), and **idempotence** (`normalise(normalise(x)) == normalise(x)`).

## How

- `proptest! { #[test] fn prop(x in strategy) { prop_assert!(...); } }`.
- Strategies: ranges, `any::<T>()`, regex strings, `prop::collection::vec(s, 0..n)`.
- Properties: round-trip, oracle, invariant, idempotence.
- Read the shrunk minimal case when a property fails.
- Commit `proptest-regressions/`.

## Common mistakes

**Re-implementing the function inside the property.** Test properties (round trip, invariants), not the same logic twice.

**Strategies that are too narrow.** Include empty, huge and Unicode inputs.

**Ignoring the regressions folder.** Commit it so found bugs stay tested.

## Key points

- Properties must hold for all inputs; proptest generates and checks them.
- Failing inputs are shrunk to minimal examples.
- Round-trip, oracle, invariant and idempotence properties are the usual shapes.
- Regression files keep found cases in the suite.
