# Decode with validation

Write fn decode(buf: &[u8]) -> Result<Option<(Record, usize)>, String> that reads one record from the start of a buffer, returns how many bytes it used, returns Ok(None) when the buffer is too short (end of log or torn write), and Err on a checksum mismatch. Test a round trip, a truncated record and a corrupted byte.

## Hints

- The header is 13 bytes, crc (4) + kind (1) + two lengths (4 + 4).
- u32::from_le_bytes(buf[5..9].try_into().unwrap()) reads a length.
- Recompute the checksum over the body and compare.

## Explanation

Distinguishing "not enough bytes" from "bytes are wrong" is what lets the store recover after a crash, truncate the torn tail and keep everything before it. Little-endian byte order is fixed so files move between machines.

## Checklist

- Write fn decode(buf: &[u8]) -> Result<Option<(Record, usize)>, String> that reads one record from the start of a buffer, returns how many bytes it used, returns Ok(None) when the buffer is too short (end of log or torn write), and Err on a checksum mismatch
- Test a round trip, a truncated record and a corrupted byte
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
