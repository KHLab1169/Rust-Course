//! Hidden tests for exercise W2.2a, "The full engine with offsets".
//!
//! Each case is one #[test] function, named by the /// line above it; the course's grader puts the
//! cases in a test module after the learner's code (rsgrade.test_module). Code before the first case
//! is shared by all of them. A case marked // forbid: fails when the learner's code matches one of
//! its [pattern, message] pairs (see lessons/README.md).

fn tmp(name: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("course_{}_{name}", std::process::id()));
    let _ = std::fs::remove_file(&p);
    p
}

/// Persists across reopen
#[test]
fn case_01() {
    let p = tmp("w22_persist.log");
    {
        let mut kv = KvStore::open(&p).unwrap();
        kv.set(b"a", b"1").unwrap();
        kv.set(b"b", b"2").unwrap();
        kv.set(b"a", b"3").unwrap();
        assert_eq!(kv.get(b"a").unwrap(), Some(b"3".to_vec()), "get(a) before reopening");
    }
    let mut kv = KvStore::open(&p).unwrap();
    assert_eq!(kv.get(b"a").unwrap(), Some(b"3".to_vec()), "get(a) after reopening");
    assert_eq!(kv.get(b"b").unwrap(), Some(b"2".to_vec()), "get(b) after reopening");
    assert_eq!(kv.len(), 2, "len after reopening");
    let _ = std::fs::remove_file(&p);
}

/// Removes across reopen
#[test]
fn case_02() {
    let p = tmp("w22_remove.log");
    {
        let mut kv = KvStore::open(&p).unwrap();
        kv.set(b"a", b"1").unwrap();
        kv.set(b"b", b"2").unwrap();
        assert!(kv.remove(b"b").unwrap(), "remove(b) of a key that exists");
        assert!(!kv.remove(b"zz").unwrap(), "remove of a missing key");
        assert_eq!(kv.get(b"b").unwrap(), None, "get(b) right after removing it");
    }
    let mut kv = KvStore::open(&p).unwrap();
    assert_eq!(kv.get(b"b").unwrap(), None, "get(b) after reopening: the tombstone keeps it removed");
    assert_eq!(kv.len(), 1, "len after reopening");
    let _ = std::fs::remove_file(&p);
}

/// Recovers from a torn tail
#[test]
fn case_03() {
    use std::io::Write;
    let p = tmp("w22_torn.log");
    {
        let mut kv = KvStore::open(&p).unwrap();
        kv.set(b"k", b"v").unwrap();
    }
    let mut f = std::fs::OpenOptions::new().append(true).open(&p).unwrap();
    f.write_all(&[9, 9, 9, 9, 1, 50, 0]).unwrap(); // half a record
    drop(f);
    let mut kv = KvStore::open(&p).unwrap();
    assert_eq!(kv.get(b"k").unwrap(), Some(b"v".to_vec()), "get(k) after a torn write");
    kv.set(b"k2", b"v2").unwrap();
    drop(kv);
    let mut kv = KvStore::open(&p).unwrap();
    assert_eq!(kv.get(b"k2").unwrap(), Some(b"v2".to_vec()), "a write after recovery, read after reopening");
    assert_eq!(kv.len(), 2, "len");
    let _ = std::fs::remove_file(&p);
}

/// An empty store
#[test]
fn case_04() {
    let p = tmp("w22_empty.log");
    let mut kv = KvStore::open(&p).unwrap();
    assert_eq!(kv.len(), 0, "len of a new store");
    assert_eq!(kv.get(b"x").unwrap(), None, "get from a new store");
    let _ = std::fs::remove_file(&p);
}
