# The full engine with offsets

Build KvStore with open, set, get (reading the value from disk by offset), remove (writing a tombstone) and len, using your encode and decode functions. Test persistence across reopen, removal across reopen, and recovery from a torn final record.

## Hints

- Keep index HashMap<Vec<u8>, u64> pointing at the start of each key's latest record.
- Before appending, get the offset with file.seek(SeekFrom::End(0)).
- To test recovery, append a few garbage bytes to the file before reopening; open should ignore them.

## Explanation

Truncating the torn tail on open is what makes later appends land right after the last good record; without it, new data would follow the garbage and be unreachable. The recovery test simulates a crash mid-write, the kind of test most storage bugs hide behind.

## Checklist

- Build KvStore with open, set, get (reading the value from disk by offset), remove (writing a tombstone) and len, using your encode and decode functions
- Test persistence across reopen, removal across reopen, and recovery from a torn final record
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
