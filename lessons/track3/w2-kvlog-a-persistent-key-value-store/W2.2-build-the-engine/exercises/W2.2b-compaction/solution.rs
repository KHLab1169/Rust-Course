impl KvStore {
    pub fn compact(&mut self, path: &Path) -> io::Result<()> {
        let tmp_path = path.with_extension("compact");
        let mut out = File::create(&tmp_path)?;
        let keys: Vec<Vec<u8>> = self.index.keys().cloned().collect();
        for key in keys {
            if let Some(value) = self.get(&key)? {
                out.write_all(&encode(1, &key, &value))?;
            }
        }
        out.sync_all()?;                   // the new file is safely on disk
        drop(out);
        std::fs::rename(&tmp_path, path)?; // atomic replace on the same filesystem
        *self = KvStore::open(path)?;      // reload index and file handle
        Ok(())
    }
}

#[test]
fn compaction_shrinks_file() {
    let p = std::env::temp_dir().join("kvstore_compact.log");
    let _ = std::fs::remove_file(&p);
    let mut kv = KvStore::open(&p).unwrap();
    for i in 0..1000 {
        kv.set(b"counter", i.to_string().as_bytes()).unwrap();
    }
    let before = std::fs::metadata(&p).unwrap().len();
    kv.compact(&p).unwrap();
    let after = std::fs::metadata(&p).unwrap().len();
    assert!(after < before / 100, "{before} -> {after}");
    drop(kv);
    let mut kv = KvStore::open(&p).unwrap();
    assert_eq!(kv.get(b"counter").unwrap(), Some(b"999".to_vec()));
}