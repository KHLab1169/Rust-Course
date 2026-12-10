use std::ffi::{c_char, CStr};

/// Counts whitespace-separated words in a NUL-terminated C string.
///
/// # Safety
/// `text` must be null or point to a valid NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn word_count(text: *const c_char) -> usize {
    if text.is_null() {
        return 0;
    }
    // SAFETY: the caller guarantees a valid NUL-terminated string.
    let s = unsafe { CStr::from_ptr(text) };
    String::from_utf8_lossy(s.to_bytes()).split_whitespace().count()
}

// C side:   size_t word_count(const char *text);
// Cargo:    [lib] crate-type = ["cdylib"]
// Build:    cargo build --release  -> target/release/libwords.so
// Link:     cc main.c -L target/release -lwords

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;
    #[test]
    fn counts() {
        let c = CString::new("one two  three").unwrap();
        assert_eq!(unsafe { word_count(c.as_ptr()) }, 3);
        assert_eq!(unsafe { word_count(std::ptr::null()) }, 0);
    }
}