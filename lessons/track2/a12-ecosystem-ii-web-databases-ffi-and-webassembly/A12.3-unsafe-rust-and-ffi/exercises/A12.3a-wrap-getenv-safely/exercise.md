# Wrap getenv safely

Call C's getenv through an extern block and write a safe wrapper fn c_getenv(name: &str) -> Option<String> that handles null pointers and invalid UTF-8. Compare its result with std::env::var for PATH.

## Hints

- fn getenv(name: *const c_char) -> *mut c_char;
- Check for null with ptr.is_null() before using CStr::from_ptr.
- to_str() returns a Result because the bytes may not be UTF-8.

## Explanation

The wrapper turns every C failure mode (null, bad bytes, interior NUL) into None, so callers never touch unsafe code. Copying into a String matters because the C library may change its environment memory later.

## Checklist

- Call C's getenv through an extern block and write a safe wrapper fn c_getenv(name: &str) -> Option<String> that handles null pointers and invalid UTF-8
- Compare its result with std::env::var for PATH
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
