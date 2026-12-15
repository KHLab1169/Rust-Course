use std::ffi::{c_char, CStr};

/// Counts whitespace-separated words in a NUL-terminated C string.
///
/// # Safety
/// `text` must be null or point to a valid NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn word_count(text: *const c_char) -> usize {
    todo!()
}

// C side:   size_t word_count(const char *text);
// Cargo:    [lib] crate-type = ["cdylib"]
