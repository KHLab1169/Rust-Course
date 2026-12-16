//! Hidden tests for exercise A14.1b, "Verify a download's checksum".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

// Gives its bytes in reads of at most `most` bytes, then ends or fails.
struct Source {
    left: Vec<u8>,
    most: usize,
    fails: bool,
}

impl Read for Source {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.left.is_empty() && self.fails {
            return Err(io::Error::other("the disk went away"));
        }
        let n = self.left.len().min(self.most).min(buf.len());
        buf[..n].copy_from_slice(&self.left[..n]);
        self.left.drain(..n);
        Ok(n)
    }
}

fn source(bytes: &[u8], most: usize, fails: bool) -> Source {
    Source { left: bytes.to_vec(), most, fails }
}

/// Every byte, in order
#[test]
fn case_01() {
    let mut seen = Vec::new();
    let result = read_in_chunks(&b"hello"[..], |chunk| seen.extend_from_slice(chunk));
    assert!(result.is_ok(), "reading \"hello\" should be Ok, got {result:?}");
    assert_eq!(String::from_utf8_lossy(&seen), "hello", "the bytes passed to update for \"hello\"");
    let mut seen = Vec::new();
    let result = read_in_chunks(&b""[..], |chunk| seen.extend_from_slice(chunk));
    assert!(result.is_ok() && seen.is_empty(), "an empty file should be Ok, with no bytes");
}

/// Short reads
#[test]
fn case_02() {
    let text = b"a reader may return a few bytes at a time";
    let mut seen = Vec::new();
    let result = read_in_chunks(source(text, 7, false), |chunk| seen.extend_from_slice(chunk));
    assert!(result.is_ok(), "a reader that gives 7 bytes at a time should be Ok, got {result:?}");
    assert_eq!(String::from_utf8_lossy(&seen), String::from_utf8_lossy(text), "the bytes passed to update, from a reader that gives 7 bytes at a time");
}

/// In chunks
#[test]
fn case_03() {
    let big: Vec<u8> = (0..300_000u32).map(|i| (i % 251) as u8).collect();
    let (mut seen, mut largest) = (Vec::new(), 0);
    let result = read_in_chunks(source(&big, usize::MAX, false), |chunk| {
        largest = largest.max(chunk.len());
        seen.extend_from_slice(chunk);
    });
    assert!(result.is_ok(), "reading 300,000 bytes should be Ok, got {result:?}");
    assert!(seen == big, "the pieces of a 300,000-byte file should add up to the same bytes in the same order");
    assert!(largest <= 64 * 1024, "the largest piece was {largest} bytes, more than 64 KiB: a large file would fill the memory");
}

/// A read that fails
#[test]
fn case_04() {
    let result = read_in_chunks(source(b"some", 4, true), |_| {});
    match result {
        Ok(()) => panic!("the second read failed, so read_in_chunks should return that error, got Ok"),
        Err(e) => assert_eq!(e.to_string(), "the disk went away", "the error that read_in_chunks returns"),
    }
}

/// Exit codes
#[test]
fn case_05() {
    assert_eq!(exit_code(&Ok(true)), 0, "the exit code when the digests match");
    assert_eq!(exit_code(&Ok(false)), 1, "the exit code when the digests differ");
    assert_eq!(exit_code(&Err(io::Error::other("no file"))), 2, "the exit code when the file can't be read");
}
