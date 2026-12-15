# Decode with validation

Write decode, which reads one record from the start of a buffer and returns it with the number of bytes it used. It returns Ok(None) when the buffer is too short (the end of the log or a torn write), and Err when the bytes are wrong. Test a round trip, a truncated record and a corrupted byte.

Specification:
- Record, checksum and encode are written for you. A record is crc (4 bytes), kind (1: Set, 2: Remove), key length (4), value length (4), then the key and value bytes. Numbers are little-endian, and crc is checksum of everything after it.
- pub fn decode(buf: &[u8]) -> Result<Option<(Record, usize)>, String> decodes the record at the start of buf and returns Ok(Some((record, bytes used))). Bytes after the record are ignored.
- It returns Ok(None) if buf is shorter than the 13-byte header, or shorter than the whole record.
- It returns Err if the checksum doesn't match, or the kind isn't 1 or 2.

Examples:
- For bytes = encode(&r), decode(&bytes) is Ok(Some((r, bytes.len()))).

Edge cases: decode(&bytes[..bytes.len() - 1]) and decode(&[]) are Ok(None). Flipping any byte of the body makes it Err.

## Hints

- The header is 13 bytes, crc (4) + kind (1) + two lengths (4 + 4).
- u32::from_le_bytes(buf[5..9].try_into().unwrap()) reads a length.
- Check the length before the checksum, then recompute the checksum over buf[4..total] and compare.

## Explanation

Distinguishing "not enough bytes" from "bytes are wrong" is what lets the store recover after a crash, truncate the torn tail and keep everything before it. Little-endian byte order is fixed so files move between machines.
