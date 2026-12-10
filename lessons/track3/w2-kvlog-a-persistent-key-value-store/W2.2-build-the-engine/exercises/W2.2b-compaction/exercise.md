# Compaction

Add compact(&mut self, path: &Path) that writes only the latest value of every live key into a new file, syncs it, renames it over the original, and rebuilds the index. Test that the file shrinks and every key still reads correctly after reopening.

## Hints

- Read each live value with get, write records into path.with_extension("compact").
- Call sync_all on the new file before std::fs::rename.
- Reopen the store from the original path to rebuild the index and file handle.

## Explanation

Writing to a temporary file and renaming it means a crash during compaction leaves the old file intact; rename is atomic on the same filesystem. Overwrites of one key are the worst case for log growth, which is exactly what the test exercises.

## Checklist

- Add compact(&mut self, path: &Path) that writes only the latest value of every live key into a new file, syncs it, renames it over the original, and rebuilds the index
- Test that the file shrinks and every key still reads correctly after reopening
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
