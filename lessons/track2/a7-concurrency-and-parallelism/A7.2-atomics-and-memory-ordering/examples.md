# Examples for A7.2

## Worked example: Counters and a stop flag

Atomics change a value without a lock. Relaxed only guarantees the operation itself is atomic, fine for counters. A Release store paired with an Acquire load also makes every write before the store visible after the load, which is what flags guarding data need. SeqCst is the simplest choice when in doubt.

## Example 1: Counters, a stop flag and compare_exchange

Eight threads incremented one atomic 80,000 times in total without a lock, and every increment counted. The stop flag used a Release store paired with an Acquire load, the standard way to signal another thread. The maximum was maintained with a `compare_exchange` retry loop, and a static atomic handed out unique IDs.

## Example 2: Release/Acquire publish data safely

The producer filled the data and then stored the flag with Release; the consumer's Acquire load that saw `true` is guaranteed to see all writes made before that store. (The Mutex here makes access safe on its own; with raw data instead, the Release/Acquire pair is exactly what would make it correct.) Spinning is only acceptable for very short waits; prefer Condvar or channels otherwise.
