use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

fn checksum(body: &[u8]) -> u32 { body.iter().fold(0u32, |h, &b| h.rotate_left(5) ^ b as u32) }

fn encode(kind: u8, key: &[u8], value: &[u8]) -> Vec<u8> {
    let mut body = vec![kind];
    body.extend((key.len() as u32).to_le_bytes());
    body.extend((value.len() as u32).to_le_bytes());
    body.extend(key);
    body.extend(value);
    let mut out = checksum(&body).to_le_bytes().to_vec();
    out.extend(body);
    out
}

/// Returns (kind, key, value, total_len) or None if incomplete or corrupt.
fn decode(buf: &[u8]) -> Option<(u8, Vec<u8>, Vec<u8>, usize)> {
    if buf.len() < 13 { return None; }
    let n = |i: usize| u32::from_le_bytes(buf[i..i + 4].try_into().unwrap()) as usize;
    let (klen, vlen) = (n(5), n(9));
    let total = 13 + klen + vlen;
    if buf.len() < total || checksum(&buf[4..total]) != n(0) as u32 { return None; }
    Some((buf[4], buf[13..13 + klen].to_vec(), buf[13 + klen..total].to_vec(), total))
}

pub struct KvStore { file: File, index: HashMap<Vec<u8>, u64> }

impl KvStore {
    pub fn open(path: &Path) -> io::Result<Self> {
        let mut file = OpenOptions::new().read(true).append(true).create(true).open(path)?;
        let mut buf = Vec::new();
        file.seek(SeekFrom::Start(0))?;
        file.read_to_end(&mut buf)?;
        let mut index = HashMap::new();
        let mut pos = 0usize;
        while let Some((kind, key, _, total)) = decode(&buf[pos..]) {
            if kind == 1 { index.insert(key, pos as u64); } else { index.remove(&key); }
            pos += total;
        }
        if pos < buf.len() {
            file.set_len(pos as u64)?; // drop a torn or corrupt tail
        }
        Ok(KvStore { file, index })
    }

    fn append(&mut self, rec: &[u8]) -> io::Result<u64> {
        let offset = self.file.seek(SeekFrom::End(0))?;
        self.file.write_all(rec)?;
        Ok(offset)
    }

    pub fn set(&mut self, key: &[u8], value: &[u8]) -> io::Result<()> {
        let off = self.append(&encode(1, key, value))?;
        self.index.insert(key.to_vec(), off);
        Ok(())
    }

    pub fn remove(&mut self, key: &[u8]) -> io::Result<bool> {
        if self.index.remove(key).is_none() { return Ok(false); }
        self.append(&encode(2, key, &[]))?;
        Ok(true)
    }

    pub fn get(&mut self, key: &[u8]) -> io::Result<Option<Vec<u8>>> {
        let Some(&off) = self.index.get(key) else { return Ok(None) };
        self.file.seek(SeekFrom::Start(off))?;
        let mut header = [0u8; 13];
        self.file.read_exact(&mut header)?;
        let klen = u32::from_le_bytes(header[5..9].try_into().unwrap()) as usize;
        let vlen = u32::from_le_bytes(header[9..13].try_into().unwrap()) as usize;
        let mut rest = vec![0u8; klen + vlen];
        self.file.read_exact(&mut rest)?;
        Ok(Some(rest[klen..].to_vec()))
    }

    pub fn len(&self) -> usize { self.index.len() }

    pub fn is_empty(&self) -> bool { self.index.is_empty() }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tmp(name: &str) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(name);
        let _ = std::fs::remove_file(&p);
        p
    }

    #[test]
    fn persists_and_removes() {
        let p = tmp("kvstore_persist.log");
        {
            let mut kv = KvStore::open(&p).unwrap();
            kv.set(b"a", b"1").unwrap();
            kv.set(b"b", b"2").unwrap();
            kv.set(b"a", b"3").unwrap();
            assert!(kv.remove(b"b").unwrap());
        }
        let mut kv = KvStore::open(&p).unwrap();
        assert_eq!(kv.get(b"a").unwrap(), Some(b"3".to_vec()));
        assert_eq!(kv.get(b"b").unwrap(), None);
        assert_eq!(kv.len(), 1);
    }

    #[test]
    fn recovers_from_torn_tail() {
        let p = tmp("kvstore_torn.log");
        {
            let mut kv = KvStore::open(&p).unwrap();
            kv.set(b"k", b"v").unwrap();
        }
        let mut f = OpenOptions::new().append(true).open(&p).unwrap();
        f.write_all(&[9, 9, 9, 9, 1, 50, 0]).unwrap(); // half a record
        drop(f);
        let mut kv = KvStore::open(&p).unwrap();
        assert_eq!(kv.get(b"k").unwrap(), Some(b"v".to_vec()));
        kv.set(b"k2", b"v2").unwrap();
        drop(kv);
        let mut kv = KvStore::open(&p).unwrap();
        assert_eq!(kv.get(b"k2").unwrap(), Some(b"v2".to_vec()), "writes after recovery are readable");
    }
}
