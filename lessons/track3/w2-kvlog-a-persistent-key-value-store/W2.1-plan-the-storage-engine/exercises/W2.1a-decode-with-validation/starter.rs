#[derive(Debug, PartialEq)]
pub enum Record {
    Set { key: Vec<u8>, value: Vec<u8> },
    Remove { key: Vec<u8> },
}

fn checksum(body: &[u8]) -> u32 {
    body.iter().fold(0u32, |h, &b| h.rotate_left(5) ^ b as u32)
}

pub fn encode(r: &Record) -> Vec<u8> {
    let (kind, key, value): (u8, &[u8], &[u8]) = match r {
        Record::Set { key, value } => (1, key, value),
        Record::Remove { key } => (2, key, &[]),
    };
    let mut body = vec![kind];
    body.extend_from_slice(&(key.len() as u32).to_le_bytes());
    body.extend_from_slice(&(value.len() as u32).to_le_bytes());
    body.extend_from_slice(key);
    body.extend_from_slice(value);
    let mut out = checksum(&body).to_le_bytes().to_vec();
    out.extend(body);
    out
}

pub fn decode(buf: &[u8]) -> Result<Option<(Record, usize)>, String> {
    todo!()
}
