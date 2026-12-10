# Write the design notes

Write a DESIGN.md covering the record format, the in-memory index (key to file offset), what happens on startup, how compaction works, and the durability guarantee (when a write is safe from power loss).

## Hints

- On startup, replay the log from the beginning to rebuild the index.
- Compaction writes only live keys to a new file, then atomically renames it over the old one.
- A write is durable only after the file is flushed and synced with sync_data.

## Explanation

Design notes like this are what interviewers love to discuss, because they show you understand the trade-offs (speed versus durability, space versus write amplification), not only the code.

## Checklist

- Write a DESIGN.md covering the record format, the in-memory index (key to file offset), what happens on startup, how compaction works, and the durability guarantee (when a write is safe from power loss)
- You could explain each point out loud to someone else
