# The full engine with offsets

Build KvStore with open, set, get (reading the value from disk by offset), remove (writing a tombstone) and len, using the encode and decode functions. Test persistence across reopen, removal across reopen, and recovery from a torn final record.

Specification:
- checksum, encode(kind, key, value) and decode(buf), which returns Some((kind, key, value, total_len)) or None for an incomplete or corrupt record, are written for you. Kind 1 is a set, kind 2 a tombstone.
- pub fn open(path: &Path) -> io::Result<KvStore> opens or creates the log, replays every record to build the index (key to the offset of its latest set), and truncates the file after the last good record.
- set(&mut self, key, value) -> io::Result<()> appends a set record. remove(&mut self, key) -> io::Result<bool> appends a tombstone and returns true if the key existed, or writes nothing and returns false.
- get(&mut self, key) -> io::Result<Option<Vec<u8>>> reads the value from the file at the indexed offset. len(&self) is the number of live keys, and is_empty(&self) is written for you.

Examples:
- After set a = 1, set b = 2, set a = 3 and remove b, reopening the file gives get(b"a") = Some(b"3"), get(b"b") = None and len() = 1.

Edge cases: garbage bytes after the last record are dropped on open, and later writes are still readable after reopening. remove of a missing key is Ok(false).

## Hints

- Keep index HashMap<Vec<u8>, u64> pointing at the start of each key's latest record.
- Before appending, get the offset with file.seek(SeekFrom::End(0)).
- In open, replay with while let Some(..) = decode(&buf[pos..]), then file.set_len(pos) if anything is left over.

## Explanation

Truncating the torn tail on open is what makes later appends land right after the last good record; without it, new data would follow the garbage and be unreachable. The recovery test simulates a crash mid-write, the kind of test most storage bugs hide behind.
