//! Hidden tests for exercise W2.2b, "Compaction".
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

fn size(p: &Path) -> u64 {
    std::fs::metadata(p).unwrap().len()
}

/// The file shrinks
#[test]
fn case_01() {
    let p = tmp("w22b_shrink.log");
    let mut kv = KvStore::open(&p).unwrap();
    for i in 0..1000 {
        kv.set(b"counter", i.to_string().as_bytes()).unwrap();
    }
    let before = size(&p);
    kv.compact(&p).unwrap();
    let after = size(&p);
    assert!(after < before / 100, "file size after compact: {before} -> {after}");
    assert_eq!(kv.get(b"counter").unwrap(), Some(b"999".to_vec()), "get(counter) right after compact");
    drop(kv);
    let mut kv = KvStore::open(&p).unwrap();
    assert_eq!(kv.get(b"counter").unwrap(), Some(b"999".to_vec()), "get(counter) after reopening");
    let _ = std::fs::remove_file(&p);
}

/// Every key survives, removed keys stay removed
#[test]
fn case_02() {
    let p = tmp("w22b_keys.log");
    let mut kv = KvStore::open(&p).unwrap();
    kv.set(b"a", b"apple").unwrap();
    kv.set(b"b", b"banana").unwrap();
    kv.set(b"c", b"cherry").unwrap();
    kv.set(b"a", b"apricot").unwrap();
    kv.remove(b"b").unwrap();
    kv.compact(&p).unwrap();
    assert_eq!(kv.len(), 2, "len right after compact");
    kv.set(b"d", b"date").unwrap();
    drop(kv);
    let mut kv = KvStore::open(&p).unwrap();
    assert_eq!(kv.get(b"a").unwrap(), Some(b"apricot".to_vec()), "get(a) after compact and reopen");
    assert_eq!(kv.get(b"b").unwrap(), None, "get(b), removed before compact");
    assert_eq!(kv.get(b"c").unwrap(), Some(b"cherry".to_vec()), "get(c)");
    assert_eq!(kv.get(b"d").unwrap(), Some(b"date".to_vec()), "get(d), set after compact");
    let _ = std::fs::remove_file(&p);
}

/// An empty store
#[test]
fn case_03() {
    let p = tmp("w22b_empty.log");
    let mut kv = KvStore::open(&p).unwrap();
    kv.set(b"x", b"1").unwrap();
    kv.remove(b"x").unwrap();
    kv.compact(&p).unwrap();
    assert_eq!(size(&p), 0, "file size after compacting a store with no live keys");
    assert_eq!(kv.len(), 0, "len");
    let _ = std::fs::remove_file(&p);
}
