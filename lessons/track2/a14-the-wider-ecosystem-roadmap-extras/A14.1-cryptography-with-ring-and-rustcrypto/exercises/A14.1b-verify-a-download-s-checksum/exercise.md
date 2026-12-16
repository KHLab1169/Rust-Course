# Verify a download's checksum

Write a small command-line tool that takes a file path and an expected SHA-256 hex digest, hashes the file in chunks (so large files don't need to fit in memory), and exits with code 0 if they match or 1 with a clear message if not. Use your from_hex and constant_time_eq from the previous exercise, or the hex crate.

Write the reading loop and the exit code here first, without the hash. Then, in your own project, pass each chunk to a Sha256 from the sha2 crate.

Specification:
- fn read_in_chunks(reader: impl Read, update: impl FnMut(&[u8])) -> io::Result<()> reads everything from reader in pieces of at most 64 KiB, and calls update with each piece, in order. If a read fails, it returns that error.
- fn exit_code(matches: &io::Result<bool>) -> i32 gives 0 when the digests match, 1 when they don't, and 2 when the file couldn't be read.

Examples:
- Reading the bytes of "hello" calls update with pieces that together are "hello".

Edge cases: a read may return fewer bytes than you asked for, and that doesn't mean the file has ended. Only a read of 0 bytes does. An empty file is not an error.

## Hints

- read(&mut buf) returns how many bytes it put in the buffer, so only &buf[..n] is new.
- In your project: Sha256::new(), then pass each chunk to hasher.update. finalize() gives the digest; compare it with the expected bytes.
- Print the mismatch to stderr, then call std::process::exit with the code.

## Explanation

Reading in chunks keeps memory flat for multi-gigabyte files. Distinct exit codes (0 match, 1 mismatch, 2 usage or I/O error) let a CI script or test harness react correctly, which matters when you verify downloaded test fixtures or build artefacts.

## Checklist

- In your project, the tool hashes the file in chunks with SHA-256
- Exit code 0 on match, 1 on mismatch, 2 on bad input
- Tested with a correct and a deliberately wrong digest
