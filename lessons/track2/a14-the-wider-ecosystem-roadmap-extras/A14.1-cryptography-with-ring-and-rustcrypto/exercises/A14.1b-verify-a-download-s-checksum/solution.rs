use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::Read;

fn sha256_file(path: &str) -> std::io::Result<Vec<u8>> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher.finalize().to_vec())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let [_, path, expected] = &args[..] else {
        eprintln!("usage: checksum FILE SHA256_HEX");
        std::process::exit(2);
    };
    let Some(want) = hex::decode(expected).ok() else {
        eprintln!("expected digest is not valid hex");
        std::process::exit(2);
    };
    match sha256_file(path) {
        Ok(got) if constant_time_eq(&got, &want) => println!("OK {path}"),
        Ok(got) => {
            eprintln!("MISMATCH {path}: got {}", hex::encode(got));
            std::process::exit(1);
        }
        Err(e) => {
            eprintln!("cannot read {path}: {e}");
            std::process::exit(2);
        }
    }
}