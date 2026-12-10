# Cryptography with ring and RustCrypto

Use vetted crates instead of writing crypto yourself: hashing and HMAC with RustCrypto's sha2 and hmac or with ring, authenticated encryption with aes-gcm or chacha20poly1305, and constant-time comparison for secrets. Know that sodiumoxide is archived and what replaced it.

## Idea

The first rule of cryptography in any language is **don't invent it**. Rust's ecosystem has two well-reviewed families of crates. **RustCrypto** is a set of small pure-Rust crates, one per algorithm: `sha2` for hashing, `hmac` for keyed signatures, `aes-gcm` and `chacha20poly1305` for authenticated encryption, `argon2` for password hashing. **ring** bundles a curated set of primitives in one audited crate with a deliberately small API. **sodiumoxide**, the libsodium binding listed on the roadmap, was archived by its maintainers; `dryoc` offers a libsodium-compatible API in pure Rust.

Knowing which primitive answers which question matters more than any API. A **hash** (SHA-256) detects accidental changes: anyone can recompute it. An **HMAC** proves a message came from someone with the shared key, which is how webhook signatures work. **Authenticated encryption** keeps data secret *and* detects tampering. **Password hashing** (argon2) is deliberately slow so stolen hashes are expensive to crack.

One habit applies everywhere secrets are compared: use a **constant-time** comparison, because `==` stops at the first different byte and the time it takes leaks information.

## How

- Hash: `Sha256::digest(data)`; incremental: `Sha256::new()`, `update`, `finalize`.
- HMAC: `Hmac::<Sha256>::new_from_slice(key)`, `update`, `finalize`; verify with `verify_slice` (constant time).
- Encrypt: `aes-gcm` or `chacha20poly1305` with a fresh random nonce per message.
- Passwords: `argon2`, never a plain or salted SHA-256.
- Compare secrets with constant-time functions (`subtle`, `ring::constant_time`, `verify_slice`).

## Common mistakes

**Inventing a scheme** ("XOR with a key", "hash twice"). Use a standard construction from a vetted crate.

**Comparing tokens or HMAC tags with ==.** Use a constant-time comparison.

**Reusing a nonce** with AES-GCM or ChaCha20-Poly1305: it breaks both secrecy and integrity.

**Hashing passwords with SHA-256.** Use argon2 (or bcrypt or scrypt), which are slow on purpose.

## Key points

- RustCrypto (one crate per algorithm) and ring (one curated crate) are the standard choices.
- Hash for accidents, HMAC for authenticity, AEAD for secrecy plus integrity, argon2 for passwords.
- Compare secrets in constant time.
- sodiumoxide is archived; dryoc is a pure-Rust alternative.
