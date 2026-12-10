# Build the engine

Implement open (replay and recover), set, get, remove and compaction on top of the record format, with tests that reopen the store to prove data persists.

## Idea

The engine turns the record format into a working store. **`open`** reads the file from the start, decoding records one by one: a set inserts `key → (offset, length)` into the index, a tombstone removes the key, and a torn or corrupted tail is truncated. Storing positions rather than values keeps memory proportional to the number of keys, not the data size; small stores may keep values in memory, as the original sketch does.

**`set`** appends a record and updates the index; **`get`** looks up the position, seeks and reads the value; **`remove`** appends a tombstone and removes the key (returning whether it existed). Track **stale bytes**, the space taken by superseded records, so the store knows when compaction is worthwhile (for example when more than half the file is stale).

**Compaction** writes every live record to a new file (`data.compact`), calls `sync_all`, then **atomically renames** it over the old file, so a crash leaves either the old file or the new one, never a mix; the index is rebuilt with the new offsets. Tests prove persistence by **reopening**: set values, drop the store, open it again from the same path, and check everything is still there, including removals and the result of a compaction.

## How

- Index `HashMap<Vec<u8>, (u64, u32)>`: key → offset and length of the value.
- `set`: append, then update the index; count superseded bytes as stale.
- `get`: index lookup, `seek`, `read_exact`.
- Compact: write live records to a temp file, `sync_all`, `rename` over the original.
- Test by dropping and reopening the store.

## Common mistakes

**Writing compaction output over the live file directly.** A crash mid-compaction loses data. Write elsewhere, sync, rename.

**Testing without reopening.** In-memory state can hide a broken replay.

**Counting stale space wrongly.** Superseded sets and tombstones both count; test the numbers.

## Key points

- Open replays the log into an index of positions.
- Set and remove append; get reads one value from disk.
- Compaction rewrites live data and atomically renames.
- Reopen in tests to prove persistence.
