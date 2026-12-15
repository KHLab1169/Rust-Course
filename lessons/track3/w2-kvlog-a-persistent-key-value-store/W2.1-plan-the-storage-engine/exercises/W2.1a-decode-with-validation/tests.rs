//! Hidden tests for exercise W2.1a, "Decode with validation".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn set(k: &[u8], v: &[u8]) -> Record {
    Record::Set { key: k.to_vec(), value: v.to_vec() }
}

/// Round trips
#[test]
fn case_01() {
    let r = set(b"k", b"value");
    let bytes = encode(&r);
    assert_eq!(decode(&bytes), Ok(Some((r, bytes.len()))), "decode(&encode(Set k = value))");
    let r = Record::Remove { key: b"gone".to_vec() };
    let bytes = encode(&r);
    assert_eq!(decode(&bytes), Ok(Some((r, bytes.len()))), "decode(&encode(Remove gone))");
}

/// Only the first record
#[test]
fn case_02() {
    let mut bytes = encode(&set(b"a", b"1"));
    let first = bytes.len();
    bytes.extend(encode(&set(b"b", b"22")));
    assert_eq!(decode(&bytes), Ok(Some((set(b"a", b"1"), first))), "decode of two records back to back");
    assert_eq!(decode(&bytes[first..]), Ok(Some((set(b"b", b"22"), bytes.len() - first))), "decode from the second record");
}

/// Too short
#[test]
fn case_03() {
    let bytes = encode(&set(b"k", b"value"));
    assert_eq!(decode(&bytes[..bytes.len() - 1]), Ok(None), "a record missing its last byte");
    assert_eq!(decode(&bytes[..7]), Ok(None), "half a header");
    assert_eq!(decode(&[]), Ok(None), "an empty buffer");
}

/// Corrupted bytes
#[test]
fn case_04() {
    let bytes = encode(&set(b"k", b"value"));
    for i in [4, 13, 15] {
        let mut bad = bytes.clone();
        bad[i] ^= 0x01;
        assert!(decode(&bad).is_err(), "a record with byte {i} flipped");
    }
}

/// Unknown kind
#[test]
fn case_05() {
    let mut bytes = encode(&set(b"k", b"v"));
    bytes[4] = 7;
    let crc = checksum(&bytes[4..]).to_le_bytes();
    bytes[..4].copy_from_slice(&crc);
    assert!(decode(&bytes).is_err(), "a record of kind 7 with a correct checksum");
}
