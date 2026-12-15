# Compaction

Add compact(&mut self, path: &Path) to the store from the previous exercise. It writes only the latest value of every live key into a new file, syncs it, renames it over the original, and reopens the store. Test that the file shrinks and every key still reads correctly after reopening.

Specification:
- The store from the previous exercise is written for you.
- pub fn compact(&mut self, path: &Path) -> io::Result<()> writes one set record for each live key into path.with_extension("compact"), calls sync_all on it, renames it over path, then replaces self with KvStore::open(path).
- Removed keys and old values are gone from the new file. Every live key reads the same before and after.

Examples:
- After 1000 sets of one key, compact leaves a file less than a hundredth of the size, and get(b"counter") is still the last value, before and after reopening.

Edge cases: compacting an empty store leaves an empty file. A key that was removed stays removed after compact and reopen.

## Hints

- Read each live value with get, and write records into path.with_extension("compact").
- Collect the keys into a Vec first: get needs &mut self.
- Call sync_all on the new file before std::fs::rename, then *self = KvStore::open(path)?.

## Explanation

Writing to a temporary file and renaming it means a crash during compaction leaves the old file intact; rename is atomic on the same filesystem. Overwrites of one key are the worst case for log growth, which is exactly what the test exercises.
