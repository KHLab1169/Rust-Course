# Expose Rust to C

Write a Rust function exported to C, word_count(text), that returns 0 for a null pointer. Add the C declaration and the build steps for a shared library as comments.

Specification:
- #[unsafe(no_mangle)] pub unsafe extern "C" fn word_count(text: *const c_char) -> usize returns the number of whitespace-separated words in a NUL-terminated C string.
- A null pointer gives 0. Bytes that aren't valid UTF-8 don't panic: they are read with from_utf8_lossy.
- A doc comment with a # Safety section says what C callers must guarantee.
- Comments give the C declaration (size_t word_count(const char *text);) and how to build a cdylib: these aren't graded.

Examples:
- word_count on "one two  three" is 3.

Edge cases: an empty string, or one with only spaces, has 0 words. A string with invalid UTF-8 between two words still has 2 words.

## Hints

- Mark it #[unsafe(no_mangle)] pub unsafe extern "C" fn so the symbol keeps its name.
- Check text.is_null() first, then convert with CStr::from_ptr inside an unsafe block.
- String::from_utf8_lossy(s.to_bytes()).split_whitespace().count()

## Explanation

Marking the function unsafe with a Safety section documents the contract C callers must keep. from_utf8_lossy makes the function robust to non-UTF-8 input instead of panicking across the FFI boundary, which would be undefined behaviour in older Rust versions.
