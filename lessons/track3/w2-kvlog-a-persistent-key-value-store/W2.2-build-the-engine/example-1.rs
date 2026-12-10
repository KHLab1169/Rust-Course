use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

const TOMBSTONE: u32 = u32::MAX;

struct KvStore { path: PathBuf, file: File, index: HashMap<Vec<u8>, (u64, u32)>, stale: u64, end: u64 }

impl KvStore {
    fn open(path: &Path) -> io::Result<Self> {
        let mut file = OpenOptions::new().read(true).append(true).create(true).open(path)?;
        let mut buf = Vec::new();
        file.read_to_end(&mut buf)?;
        let (mut index, mut stale, mut pos) = (HashMap::new(), 0u64, 0usize);
        while pos + 8 <= buf.len() {
            let klen = u32::from_le_bytes(buf[pos..pos + 4].try_into().unwrap()) as usize;
            let vlen = u32::from_le_bytes(buf[pos + 4..pos + 8].try_into().unwrap());
            let vbytes = if vlen == TOMBSTONE { 0 } else { vlen as usize };
            let end = pos + 8 + klen + vbytes;
            if end > buf.len() { break; }
            let key = buf[pos + 8..pos + 8 + klen].to_vec();
            let old = if vlen == TOMBSTONE { stale += (end - pos) as u64; index.remove(&key) }
                      else { index.insert(key, ((pos + 8 + klen) as u64, vlen)) };
            if let Some((_, l)) = old { stale += 8 + klen as u64 + l as u64; }
            pos = end;
        }
        file.set_len(pos as u64)?;                                   // drop a torn tail
        Ok(KvStore { path: path.into(), file, index, stale, end: pos as u64 })
    }

    fn append(&mut self, key: &[u8], value: Option<&[u8]>) -> io::Result<u64> {
        let vlen = value.map_or(TOMBSTONE, |v| v.len() as u32);
        let mut rec = (key.len() as u32).to_le_bytes().to_vec();
        rec.extend(vlen.to_le_bytes());
        rec.extend(key);
        rec.extend(value.unwrap_or(&[]));
        self.file.write_all(&rec)?;
        let value_at = self.end + 8 + key.len() as u64;
        self.end += rec.len() as u64;
        Ok(value_at)
    }

    fn set(&mut self, key: &[u8], value: &[u8]) -> io::Result<()> {
        let at = self.append(key, Some(value))?;
        if let Some((_, l)) = self.index.insert(key.to_vec(), (at, value.len() as u32)) {
            self.stale += 8 + key.len() as u64 + l as u64;
        }
        Ok(())
    }

    fn get(&mut self, key: &[u8]) -> io::Result<Option<Vec<u8>>> {
        let Some(&(at, len)) = self.index.get(key) else { return Ok(None) };
        let mut f = File::open(&self.path)?;
        f.seek(SeekFrom::Start(at))?;
        let mut v = vec![0; len as usize];
        f.read_exact(&mut v)?;
        Ok(Some(v))
    }

    fn remove(&mut self, key: &[u8]) -> io::Result<bool> {
        let Some((_, l)) = self.index.remove(key) else { return Ok(false) };
        self.append(key, None)?;
        self.stale += 2 * (8 + key.len() as u64) + l as u64;
        Ok(true)
    }

    fn compact(&mut self) -> io::Result<()> {
        let tmp = self.path.with_extension("compact");
        let mut out = File::create(&tmp)?;
        let mut keys: Vec<Vec<u8>> = self.index.keys().cloned().collect();
        keys.sort();
        for k in keys {
            let v = self.get(&k)?.unwrap();
            out.write_all(&(k.len() as u32).to_le_bytes())?;
            out.write_all(&(v.len() as u32).to_le_bytes())?;
            out.write_all(&k)?;
            out.write_all(&v)?;
        }
        out.sync_all()?;
        fs::rename(&tmp, &self.path)?;                                // atomic replace
        *self = KvStore::open(&self.path)?;
        Ok(())
    }
}

fn main() -> io::Result<()> {
    let path = std::env::temp_dir().join(format!("kvlog-demo-{}.data", std::process::id()));
    let _ = fs::remove_file(&path);
    let mut kv = KvStore::open(&path)?;
    for i in 0..50 {
        kv.set(b"counter", i.to_string().as_bytes())?;              // 50 versions of one key
    }
    kv.set(b"name", b"Ada")?;
    kv.set(b"temp", b"to be removed")?;
    kv.remove(b"temp")?;
    println!("before compaction: {} bytes, {} stale, {} live keys", kv.end, kv.stale, kv.index.len());
    kv.compact()?;
    println!("after compaction:  {} bytes, {} stale", kv.end, kv.stale);
    drop(kv);
    let mut kv = KvStore::open(&path)?;
    println!("reopened: counter={:?} name={:?} temp={:?}", kv.get(b"counter")?.map(|v| String::from_utf8(v).unwrap()), kv.get(b"name")?.map(|v| String::from_utf8(v).unwrap()), kv.get(b"temp")?);
    fs::remove_file(&path)?;
    Ok(())
}