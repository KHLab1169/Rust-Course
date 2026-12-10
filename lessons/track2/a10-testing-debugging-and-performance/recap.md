# Recap: Testing, debugging and performance

## Summary

- Depend on traits for clocks, randomness, network and mail so tests can inject fakes, spies and seeded generators.
- Property-based tests state rules for all inputs; proptest generates, shrinks and remembers failing cases.
- Round-trip and oracle properties are the most productive to start with.
- tracing gives structured, span-aware logs; rust-gdb, rust-lldb and editor debuggers understand Rust types.
- Benchmark with criterion and profile with flamegraphs before optimising.

## Functions

| Call | What it does |
| --- | --- |
| trait Clock { fn now(&self) } | A seam for injecting test doubles. |
| proptest! { fn p(x in strategy) } | A property-based test. |
| prop::collection::vec(any::<T>(), 0..n) | Generate vectors. |
| StdRng::seed_from_u64(n) | A reproducible random generator. |
| #[instrument] / info!(field, "msg") | Structured tracing. |
| criterion_group! / criterion_main! | Define benchmarks. |
| cargo flamegraph | Profile where time is spent. |

## Next

A11 tours the ecosystem crates for data, command lines and HTTP.
