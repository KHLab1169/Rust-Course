use std::io::{self, Read};

pub fn read_in_chunks(mut reader: impl Read, mut update: impl FnMut(&[u8])) -> io::Result<()> {
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            return Ok(());
        }
        update(&buf[..n]);
        if n < buf.len() {
            return Ok(());
        }
    }
}

pub fn exit_code(matches: &io::Result<bool>) -> i32 {
    match matches {
        Ok(true) => 0,
        Ok(false) => 1,
        Err(_) => 2,
    }
}

/* The rest of your project, with sha2 and hex (this main replaces the one below):

use sha2::{Digest, Sha256};
use std::fs::File;

/// From the previous exercise.
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0, |diff, (x, y)| diff | (x ^ y)) == 0
}

fn sha256_file(path: &str) -> io::Result<Vec<u8>> {
    let mut hasher = Sha256::new();
    read_in_chunks(File::open(path)?, |chunk| hasher.update(chunk))?;
    Ok(hasher.finalize().to_vec())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let [_, path, expected] = &args[..] else {
        eprintln!("usage: checksum FILE SHA256_HEX");
        std::process::exit(2);
    };
    let Ok(want) = hex::decode(expected) else {
        eprintln!("expected digest is not valid hex");
        std::process::exit(2);
    };
    let matches = sha256_file(path).map(|got| constant_time_eq(&got, &want));
    match &matches {
        Ok(true) => println!("OK {path}"),
        Ok(false) => eprintln!("MISMATCH {path}: its digest is not {expected}"),
        Err(e) => eprintln!("cannot read {path}: {e}"),
    }
    std::process::exit(exit_code(&matches));
}
*/

fn main() {
    let mut size = 0;
    let result = read_in_chunks(&b"some bytes"[..], |chunk| size += chunk.len());
    println!("{size} bytes, exit code {}", exit_code(&result.map(|()| true)));
}
