use std::io::{self, Read};

pub fn read_in_chunks(mut reader: impl Read, mut update: impl FnMut(&[u8])) -> io::Result<()> {
    todo!()
}

pub fn exit_code(matches: &io::Result<bool>) -> i32 {
    todo!()
}

fn main() {
    let mut size = 0;
    let result = read_in_chunks(&b"some bytes"[..], |chunk| size += chunk.len());
    println!("{size} bytes, exit code {}", exit_code(&result.map(|()| true)));
}
