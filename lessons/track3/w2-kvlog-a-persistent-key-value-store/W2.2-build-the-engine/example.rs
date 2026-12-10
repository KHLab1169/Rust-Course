use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

pub struct KvLog { file: File, index: HashMap<Vec<u8>, Vec<u8>> }

impl KvLog {
    pub fn open(path: &Path) -> io::Result<Self> {
        let mut file = OpenOptions::new().read(true).append(true).create(true).open(path)?;
        let mut buf = Vec::new();
        file.seek(SeekFrom::Start(0))?;
        file.read_to_end(&mut buf)?;
        let mut index = HashMap::new();
        let mut pos = 0;
        // Simplified format for this example: [klen u32][vlen u32][key][value], vlen u32::MAX = remove
        while pos + 8 <= buf.len() {
            let klen = u32::from_le_bytes(buf[pos..pos + 4].try_into().unwrap()) as usize;
            let vlen = u32::from_le_bytes(buf[pos + 4..pos + 8].try_into().unwrap());
            let vbytes = if vlen == u32::MAX { 0 } else { vlen as usize };
            if pos + 8 + klen + vbytes > buf.len() { break; } // torn tail
            let key = buf[pos + 8..pos + 8 + klen].to_vec();
            if vlen == u32::MAX { index.remove(&key); } else { index.insert(key, buf[pos + 8 + klen..pos + 8 + klen + vbytes].to_vec()); }
            pos += 8 + klen + vbytes;
        }
        Ok(KvLog { file, index })
    }

    pub fn set(&mut self, key: &[u8], value: &[u8]) -> io::Result<()> {
        let mut rec = (key.len() as u32).to_le_bytes().to_vec();
        rec.extend((value.len() as u32).to_le_bytes());
        rec.extend(key);
        rec.extend(value);
        self.file.write_all(&rec)?;
        self.index.insert(key.to_vec(), value.to_vec());
        Ok(())
    }

    pub fn get(&self, key: &[u8]) -> Option<&[u8]> { self.index.get(key).map(|v| v.as_slice()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn survives_reopen() {
        let path = std::env::temp_dir().join("kvlog_example_test.log");
        let _ = std::fs::remove_file(&path);
        {
            let mut kv = KvLog::open(&path).unwrap();
            kv.set(b"lang", b"rust").unwrap();
            kv.set(b"lang", b"Rust 2024").unwrap();
        }
        let kv = KvLog::open(&path).unwrap();
        assert_eq!(kv.get(b"lang"), Some(&b"Rust 2024"[..]));
    }
}