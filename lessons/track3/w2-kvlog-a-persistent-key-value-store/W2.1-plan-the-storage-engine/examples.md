# Examples for W2.1

## Worked example: The record format

Appending is the fastest and safest way to write to disk, since existing data is never overwritten. The checksum detects a record that was half-written when the machine crashed, so recovery can stop cleanly at the last good record. A real implementation would use the crc32fast crate.

## Example 1: A real CRC32 and why it catches corruption

The implementation reproduces the standard CRC32 check value, so it matches zlib and the `crc32fast` crate (which a real project would use for speed). A single flipped bit or two swapped bytes changes the checksum, so a corrupted record is recognised on replay instead of being returned as a wrong value. The simple rotate-and-xor checksum from the original sketch would miss some of these errors.

## Example 2: Recovering from a torn final record

The last record was cut off four bytes short, as if the power failed during the write. Replay kept the two complete records, reported where the valid log ends, and after truncating there, new writes appended cleanly. Without truncation, the next record would be glued to the torn bytes and the log would be unreadable from that point.
