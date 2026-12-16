# Benchmark the engine

Write criterion benchmarks for set and get with 10,000 keys of 16 bytes and values of 100 bytes, once with and once without sync_data after every write. Put the numbers in the README.

## Hints

- The engine needs a way to sync: add pub fn sync(&self) to KvStore that calls self.file.sync_data().
- Use a fresh temporary file per benchmark iteration group.
- iter_batched lets you set up a store without timing the setup.
- Expect syncing writes to be dramatically slower; that is the durability trade-off.

## Explanation

Reporting both numbers honestly (fast but not crash-proof versus durable but slower) is exactly how real databases document their settings.

## Checklist

- Write criterion benchmarks for set and get with 10,000 keys of 16 bytes and values of 100 bytes, once with and once without sync_data after every write
- Opening the store isn't part of the measured time
- The README says which number is crash-safe and which isn't
- Put the numbers in the README
- cargo clippy has nothing to report
