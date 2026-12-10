# Verify a download's checksum

Write a small command-line tool that takes a file path and an expected SHA-256 hex digest, hashes the file in chunks (so large files don't need to fit in memory), and exits with code 0 if they match or 1 with a clear message if not. Use your from_hex and constant_time_eq from the previous exercise, or the hex crate.

## Hints

- Sha256::new(), then hasher.update(&buf[..n]) in a loop over file.read(&mut buf).
- finalize() gives the digest; compare it with the expected bytes.
- std::process::exit(1) after printing the mismatch to stderr.

## Explanation

Reading in chunks keeps memory flat for multi-gigabyte files. Distinct exit codes (0 match, 1 mismatch, 2 usage or I/O error) let a CI script or test harness react correctly, which matters when you verify downloaded test fixtures or build artefacts.

## Checklist

- Hashes the file in chunks
- Exit code 0 on match, 1 on mismatch, 2 on bad input
- Tested with a correct and a deliberately wrong digest
