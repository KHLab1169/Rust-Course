# Recap: kvlog: a persistent key-value store

## Summary

- Log-structured storage appends every change and keeps an in-memory index of the latest offsets.
- A length-prefixed, checksummed record format allows clean recovery from torn writes.
- Replay the log on open, truncate a bad tail, and read values by seeking to their offsets.
- Compaction rewrites only live keys to a temporary file, syncs it and renames it atomically.
- Document durability guarantees and limits, and benchmark both synced and unsynced writes.

## Functions

| Call | What it does |
| --- | --- |
| OpenOptions::new().read(true).append(true).create(true) | Open a log for appending. |
| u32::to_le_bytes / from_le_bytes | A fixed binary encoding. |
| file.seek(SeekFrom::Start(off)) / read_exact | Random reads by offset. |
| file.set_len(n) | Truncate a torn tail. |
| file.sync_all() / sync_data() | Force data to disk. |
| std::fs::rename(tmp, path) | Atomically replace a file. |

## Next

W3 compiles Rust to WebAssembly for an interactive browser project.

## Explore further

- Split the log into fixed-size segments so compaction works one segment at a time.
- Add a TCP server mode speaking the SET/GET protocol from Track 2 A8.

## Repository

kvlog

## For your CV

- Built kvlog, a Bitcask-style persistent key-value store in Rust with checksummed append-only records, crash recovery and atomic compaction, published on crates.io.
- Benchmarked [N] writes/s unsynced and [M] writes/s with fsync, and documented the durability trade-offs.
