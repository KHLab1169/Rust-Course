fn records(log: &[u8]) -> (Vec<(String, String)>, usize) {
    let mut out = Vec::new();
    let mut pos = 0;
    while pos + 8 <= log.len() {
        let klen = u32::from_le_bytes(log[pos..pos + 4].try_into().unwrap()) as usize;
        let vlen = u32::from_le_bytes(log[pos + 4..pos + 8].try_into().unwrap()) as usize;
        let end = pos + 8 + klen + vlen;
        if end > log.len() {
            break;                                                 // torn: the write never finished
        }
        let key = String::from_utf8_lossy(&log[pos + 8..pos + 8 + klen]).into_owned();
        let value = String::from_utf8_lossy(&log[pos + 8 + klen..end]).into_owned();
        out.push((key, value));
        pos = end;
    }
    (out, pos)
}

fn append(log: &mut Vec<u8>, k: &str, v: &str) {
    log.extend((k.len() as u32).to_le_bytes());
    log.extend((v.len() as u32).to_le_bytes());
    log.extend(k.as_bytes());
    log.extend(v.as_bytes());
}

fn main() {
    let mut log = Vec::new();
    append(&mut log, "a", "apple");
    append(&mut log, "b", "banana");
    append(&mut log, "c", "cherry");
    let full = log.len();
    log.truncate(full - 4);                                        // power lost mid-write
    let (recovered, valid_len) = records(&log);
    println!("recovered {recovered:?}");
    println!("file is {} bytes; truncate to {valid_len} and carry on", log.len());
    log.truncate(valid_len);
    append(&mut log, "c", "cranberry");
    println!("after the next write: {:?}", records(&log).0);
}