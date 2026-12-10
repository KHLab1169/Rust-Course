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
    const HEADER: usize = 13;
    if buf.len() < HEADER {
        return Ok(None);
    }
    let u32_at = |i: usize| u32::from_le_bytes(buf[i..i + 4].try_into().unwrap()) as usize;
    let (crc, kind, klen, vlen) = (u32_at(0) as u32, buf[4], u32_at(5), u32_at(9));
    let total = HEADER + klen + vlen;
    if buf.len() < total {
        return Ok(None); // torn write at the end of the log
    }
    if checksum(&buf[4..total]) != crc {
        return Err("checksum mismatch".into());
    }
    let key = buf[HEADER..HEADER + klen].to_vec();
    let rec = match kind {
        1 => Record::Set { key, value: buf[HEADER + klen..total].to_vec() },
        2 => Record::Remove { key },
        k => return Err(format!("unknown record kind {k}")),
    };
    Ok(Some((rec, total)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip_truncated_corrupted() {
        let r = Record::Set { key: b"k".to_vec(), value: b"value".to_vec() };
        let bytes = encode(&r);
        assert_eq!(decode(&bytes).unwrap(), Some((r, bytes.len())));
        assert_eq!(decode(&bytes[..bytes.len() - 1]).unwrap(), None);
        let mut bad = bytes.clone();
        bad[15] ^= 0xFF;
        assert!(decode(&bad).is_err());
    }
}