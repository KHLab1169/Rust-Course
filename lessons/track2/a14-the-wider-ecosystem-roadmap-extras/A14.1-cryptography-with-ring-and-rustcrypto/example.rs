// Cargo.toml: sha2 = "0.10", hmac = "0.12", hex = "0.4"
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};

type HmacSha256 = Hmac<Sha256>;

fn main() {
    // A checksum: anyone can compute it, so it detects accidents, not attackers.
    let digest = Sha256::digest(b"release-1.4.2.tar.gz contents");
    println!("sha256: {}", hex::encode(digest));

    // A signature with a shared secret: only key holders can produce the tag.
    let mut mac = HmacSha256::new_from_slice(b"webhook secret").expect("HMAC accepts any key length");
    mac.update(b"{\"event\":\"push\"}");
    let tag = mac.finalize().into_bytes();

    // Verify with verify_slice, which compares in constant time.
    let mut check = HmacSha256::new_from_slice(b"webhook secret").unwrap();
    check.update(b"{\"event\":\"push\"}");
    println!("valid: {}", check.verify_slice(&tag).is_ok());
}