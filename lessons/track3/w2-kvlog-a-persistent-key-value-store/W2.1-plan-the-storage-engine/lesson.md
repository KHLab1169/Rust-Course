# Plan the storage engine

How a log-structured store works (append every change, keep an index of where each key's latest value lives, compact old entries), the on-disk record format, and what crash safety means here.

## Idea

**kvlog** is a persistent key-value store in the style of **Bitcask**, the engine behind Riak. Its core idea is simple: never modify data in place. Every `set` and `remove` is **appended** to a log file as a record, and an in-memory **index** maps each key to the position of its latest record. Reads are one index lookup plus one disk read; writes are one sequential append, which is the fastest thing a disk can do. Removes append a **tombstone** record.

Because old values are never overwritten, the log grows with every update. **Compaction** fixes that: write the live records (the latest value of each key) to a new file, then atomically replace the old one. On start-up, **opening** the store replays the log from the beginning to rebuild the index.

The on-disk **record format** must make crashes survivable. Each record carries a header with a **checksum** (CRC32) over its contents, the kind (set or remove) and the key and value lengths, followed by the bytes. If the machine loses power mid-write, the last record may be **torn** (incomplete) or corrupted; on replay, a record whose length runs past the end of the file or whose checksum doesn't match marks the end of the valid log, and the store truncates there. Durability depends on **fsync**: calling `file.sync_data()` after a write guarantees it reached the disk, at a cost, so stores often offer a choice between syncing every write and syncing periodically.

## How

- Append-only log of set and tombstone records; in-memory index of key → position.
- Reads: index lookup then one read; writes: one append.
- Replay on open to rebuild the index; compact to reclaim space.
- Record = `[crc32][kind][key_len][val_len][key][value]`, little-endian.
- On replay, stop at a torn or corrupted record and truncate; `sync_data()` for durability.

## Common mistakes

**Updating values in place.** A crash mid-write corrupts data; append instead.

**No checksums.** Corruption is returned as data; verify every record.

**Assuming a write is durable when `write` returns.** It's in the OS cache until `sync_data`.

## Key points

- Append-only log plus an in-memory index: fast writes and reads.
- Tombstones record removals; compaction reclaims space.
- Checksums and length checks detect torn and corrupted records.
- Durability needs fsync; trade it off deliberately.
