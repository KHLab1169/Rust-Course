# Examples for W2.2

## Worked example: Opening and replaying the log

This simplified version keeps values in memory to show the replay idea; the exercise version stores only offsets and reads values from disk, which is what lets Bitcask hold more data than fits in RAM. Opening in append mode guarantees every write goes to the end of the file.

## Example 1: An engine with an offset index and atomic compaction

Fifty overwrites of `counter` plus a removed key left most of the file stale. Compaction rewrote only the two live records into a new file and renamed it over the old one, shrinking the log to a few dozen bytes. Reopening from disk restored exactly the latest values, and the removed key stayed removed.

## Example 2: Persistence tests that reopen the store

Each test writes through one store, lets it go out of scope (closing the file), and checks the data through a freshly opened store, which is the only way to prove that what's in memory also reached the log. The cases cover overwrites, removals of present and absent keys, and a key set again after removal, where replay order must decide.
