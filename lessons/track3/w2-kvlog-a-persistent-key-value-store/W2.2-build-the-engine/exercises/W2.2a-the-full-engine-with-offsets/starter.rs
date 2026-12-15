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
        todo!()
    }

    fn append(&mut self, rec: &[u8]) -> io::Result<u64> {
        todo!()
    }

    pub fn set(&mut self, key: &[u8], value: &[u8]) -> io::Result<()> {
        todo!()
    }

    pub fn remove(&mut self, key: &[u8]) -> io::Result<bool> {
        todo!()
    }

    pub fn get(&mut self, key: &[u8]) -> io::Result<Option<Vec<u8>>> {
        todo!()
    }

    pub fn len(&self) -> usize { todo!() }

    pub fn is_empty(&self) -> bool { self.index.is_empty() }
}
