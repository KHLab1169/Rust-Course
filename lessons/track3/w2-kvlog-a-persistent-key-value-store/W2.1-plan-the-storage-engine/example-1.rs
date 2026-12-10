fn crc32_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    for (i, entry) in table.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
        *entry = c;
    }
    table
}

fn crc32(table: &[u32; 256], bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0u32, |c, &b| table[((c ^ b as u32) & 0xFF) as usize] ^ (c >> 8))
}

fn encode_set(table: &[u32; 256], key: &[u8], value: &[u8]) -> Vec<u8> {
    let mut body = vec![1u8];
    body.extend((key.len() as u32).to_le_bytes());
    body.extend((value.len() as u32).to_le_bytes());
    body.extend(key);
    body.extend(value);
    let mut rec = crc32(table, &body).to_le_bytes().to_vec();
    rec.extend(body);
    rec
}

fn verify(table: &[u32; 256], rec: &[u8]) -> bool {
    let stored = u32::from_le_bytes(rec[..4].try_into().unwrap());
    stored == crc32(table, &rec[4..])
}

fn main() {
    let t = crc32_table();
    println!("crc32(\"123456789\") = {:08x} (the standard check value is cbf43926)", crc32(&t, b"123456789"));
    let rec = encode_set(&t, b"user:1", b"Ada");
    println!("record: {} bytes, valid: {}", rec.len(), verify(&t, &rec));
    let mut flipped = rec.clone();
    flipped[15] ^= 0b0000_0100;                                   // one bit flips on disk
    println!("one flipped bit detected: {}", !verify(&t, &flipped));
    let mut swapped = rec.clone();
    swapped.swap(16, 17);                                          // two bytes swap places
    println!("swapped bytes detected: {}", !verify(&t, &swapped));
}