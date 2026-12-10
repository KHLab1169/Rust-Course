# Expose Rust to C

Write a Rust library function exported to C, extern "C" fn word_count(text: *const c_char) -> usize, that returns 0 for a null pointer, and a small C program header line declaring it. Explain how you would build it as a shared library.

## Hints

- Mark it #[unsafe(no_mangle)] pub extern "C" fn so the symbol keeps its name.
- Convert with CStr::from_ptr inside an unsafe block after the null check.
- In Cargo.toml: [lib] crate-type = ["cdylib"] builds a .so, .dylib or .dll.

## Explanation

Marking the function unsafe with a Safety section documents the contract C callers must keep. from_utf8_lossy makes the function robust to non-UTF-8 input instead of panicking across the FFI boundary, which would be undefined behaviour in older Rust versions.

## Checklist

- Write a Rust library function exported to C, extern "C" fn word_count(text: *const c_char) -> usize, that returns 0 for a null pointer, and a small C program header line declaring it
- Explain how you would build it as a shared library
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
