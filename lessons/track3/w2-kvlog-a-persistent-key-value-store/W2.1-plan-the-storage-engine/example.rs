/// One record in the log:
///   [crc32: u32][kind: u8][key_len: u32][val_len: u32][key bytes][value bytes]
/// kind 1 = set, 2 = remove (a "tombstone", value empty)
#[derive(Debug, PartialEq)]
pub enum Record {
    Set { key: Vec<u8>, value: Vec<u8> },
    Remove { key: Vec<u8> },
}

pub fn encode(r: &Record) -> Vec<u8> {
    let (kind, key, value): (u8, &[u8], &[u8]) = match r {
        Record::Set { key, value } => (1, key, value),
        Record::Remove { key } => (2, key, &[]),
    };
    let mut body = Vec::with_capacity(9 + key.len() + value.len());
    body.push(kind);
    body.extend_from_slice(&(key.len() as u32).to_le_bytes());
    body.extend_from_slice(&(value.len() as u32).to_le_bytes());
    body.extend_from_slice(key);
    body.extend_from_slice(value);
    let crc = body.iter().fold(0u32, |h, &b| h.rotate_left(5) ^ b as u32); // simple checksum for now
    let mut out = crc.to_le_bytes().to_vec();
    out.extend(body);
    out
}

fn main() {
    let bytes = encode(&Record::Set { key: b"lang".to_vec(), value: b"rust".to_vec() });
    println!("{} bytes: {:?}", bytes.len(), &bytes[4..13]);
}