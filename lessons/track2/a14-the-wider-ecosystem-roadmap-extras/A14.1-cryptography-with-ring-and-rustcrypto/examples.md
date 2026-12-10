# Examples for A14.1

## Worked example: Hash, sign and verify with RustCrypto

This is how a server checks a GitHub webhook: recompute the HMAC of the body with the shared secret and compare in constant time. ring offers the same building blocks (ring::digest, ring::hmac) in one audited crate. sodiumoxide, the libsodium binding the roadmap lists, was archived by its maintainers; dryoc is a pure-Rust libsodium-compatible alternative.

## Example 1: Why early-exit comparison leaks

The early-exit version takes longer the more leading bytes are right, so an attacker who can time many requests learns the secret one byte at a time. The constant-time version always does the same work. Real code uses a vetted function rather than this hand-written loop, but this is the property to look for.
