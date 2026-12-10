# Benchmark the engine

Write criterion benchmarks for set and get with 10,000 keys of 16 bytes and values of 100 bytes, once with and once without sync_data after every write. Put the numbers in the README.

## Hints

- Use a fresh temporary file per benchmark iteration group.
- iter_batched lets you set up a store without timing the setup.
- Expect syncing writes to be dramatically slower; that is the durability trade-off.

## Explanation

Reporting both numbers honestly (fast but not crash-proof versus durable but slower) is exactly how real databases document their settings.

## Checklist

- Write criterion benchmarks for set and get with 10,000 keys of 16 bytes and values of 100 bytes, once with and once without sync_data after every write
- Put the numbers in the README
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
